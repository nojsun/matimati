// The small JavaScript side of Buul: Firebase (accounts and online games) and a few browser
// features. Everything else, game and interface, is Rust (see ../src). Firebase has no Rust SDK, so
// its official web SDK is loaded from Google's CDN, in the background and only once it's needed.
//
// Values cross to Rust as JSON strings; errors are thrown as they come, and Rust reads their
// `code` (such as "auth/popup-blocked").

const FIREBASE = 'https://www.gstatic.com/firebasejs/13.1.0';

// The web app's public Firebase configuration. These values identify the project and are meant to
// be visible in website code; the Firestore security rules (firestore.rules) protect the data.
// Analytics is deliberately not loaded, so players are not tracked.
const firebaseConfig = {
  apiKey: 'AIzaSyCZ4RkwEzf5xM3X7Np_tEyqhuJebiO2eBo',
  authDomain: 'buul-maya.firebaseapp.com',
  projectId: 'buul-maya',
  storageBucket: 'buul-maya.firebasestorage.app',
  messagingSenderId: '900543220944',
  appId: '1:900543220944:web:bbf891ca227aa8875562d5',
};

// Unfinished games are cleaned up two days after they start (see cleanUpGames).
const GAME_LIFETIME_MS = 2 * 24 * 60 * 60 * 1000;

let loading = null;

function firebase() {
  loading ??= (async () => {
    const [app, a, f] = await Promise.all([
      import(`${FIREBASE}/firebase-app.js`),
      import(`${FIREBASE}/firebase-auth.js`),
      import(`${FIREBASE}/firebase-firestore.js`),
    ]);
    const firebaseApp = app.initializeApp(firebaseConfig);
    // Adding ?testsession to the address keeps the sign-in in this tab only, so two tabs can play
    // an online game against each other as two different guests (for testing).
    const testSession = new URLSearchParams(window.location.search).has('testsession');
    const auth = testSession
      ? a.initializeAuth(firebaseApp, {
          persistence: a.inMemoryPersistence,
          popupRedirectResolver: a.browserPopupRedirectResolver,
        })
      : a.getAuth(firebaseApp);
    return { a, f, auth, db: f.getFirestore(firebaseApp), provider: new a.GoogleAuthProvider() };
  })();
  return loading;
}

// Starts a listener once Firebase has loaded; returns a function that stops it, which also works
// before it has started.
function listen(start) {
  let stop = null;
  let cancelled = false;
  firebase().then(
    (fb) => {
      if (!cancelled) stop = start(fb);
    },
    (e) => console.error('Firebase did not load', e),
  );
  return () => {
    cancelled = true;
    stop?.();
  };
}

// ---- Accounts (users/{uid}: nickname, stats, createdAt) ----

// Calls back with {"uid","guest"} on every sign-in change, or null when signed out.
export function watchUser(callback) {
  return listen(({ a, auth }) =>
    a.onAuthStateChanged(auth, (user) =>
      callback(user ? JSON.stringify({ uid: user.uid, guest: user.isAnonymous }) : null),
    ),
  );
}

export async function signInWithGoogle() {
  const { a, auth, provider } = await firebase();
  await a.signInWithPopup(auth, provider);
}

// Signs a guest in anonymously so they can play online; returns their id.
export async function signInAsGuest() {
  const { a, auth } = await firebase();
  if (auth.currentUser) return auth.currentUser.uid;
  return (await a.signInAnonymously(auth)).user.uid;
}

export async function signOutUser() {
  const { a, auth } = await firebase();
  await a.signOut(auth);
}

// The player's profile as JSON, or null on their first sign-in, before they've chosen a nickname.
export async function loadProfile(uid) {
  const { f, db } = await firebase();
  const snap = await f.getDoc(f.doc(db, 'users', uid));
  if (!snap.exists()) return null;
  const data = snap.data();
  return JSON.stringify({ nickname: data.nickname, stats: data.stats });
}

// Creates the profile with the nickname the player chose, so we never copy their real name from
// their Google account.
export async function createProfile(uid, nickname) {
  const { f, db } = await firebase();
  const stats = { race: { played: 0, won: 0 }, capture: { played: 0, won: 0 } };
  await f.setDoc(f.doc(db, 'users', uid), { nickname, stats, createdAt: f.serverTimestamp() });
}

export async function saveNickname(uid, nickname) {
  const { f, db } = await firebase();
  await f.updateDoc(f.doc(db, 'users', uid), { nickname });
}

export async function recordGame(uid, mode, won) {
  const { f, db } = await firebase();
  await f.updateDoc(f.doc(db, 'users', uid), {
    [`stats.${mode}.played`]: f.increment(1),
    [`stats.${mode}.won`]: f.increment(won ? 1 : 0),
  });
}

// Firebase only deletes an account right after a sign-in, so we ask Google to confirm first. Then
// the player's online games and record are erased, and finally the account itself.
export async function deleteAccount() {
  const { a, f, auth, db, provider } = await firebase();
  const user = auth.currentUser;
  if (!user) return;
  await a.reauthenticateWithPopup(user, provider);
  const games = await f.getDocs(f.query(f.collection(db, 'games'), f.where('uids', 'array-contains', user.uid)));
  await Promise.all(games.docs.map((g) => f.deleteDoc(g.ref)));
  await f.deleteDoc(f.doc(db, 'users', user.uid));
  await a.deleteUser(user);
}

// ---- Online games (games/{6-digit code}) ----
// Player A creates the game and player B joins it with the code; then each move writes the whole
// game state, and both players watch it live.

const randomCode = () => String(Math.floor(Math.random() * 1_000_000)).padStart(6, '0');

// Deletes this player's games that are over two days old, and, when starting a new game, their
// old invitations nobody joined. Runs on the players' own devices, so it needs no paid server
// features; a game abandoned by both players is removed the next time either of them is online.
export async function cleanUpGames(uid, keepCode, dropWaiting) {
  const { f, db } = await firebase();
  const mine = await f.getDocs(f.query(f.collection(db, 'games'), f.where('uids', 'array-contains', uid)));
  const now = Date.now();
  await Promise.all(
    mine.docs
      .filter((g) => g.id !== keepCode)
      .filter((g) => {
        const data = g.data();
        return (data.expireAt?.toMillis() ?? 0) < now || (dropWaiting && data.status === 'waiting');
      })
      .map((g) => f.deleteDoc(g.ref).catch(() => {})),
  );
}

// `player` and `state` are JSON; returns the new game's code.
export async function createGame(mode, player, state) {
  const { f, db } = await firebase();
  const me = JSON.parse(player);
  await cleanUpGames(me.uid, null, true).catch(() => {});
  // The rules only allow creating a game whose code isn't taken, so a clash fails and we retry.
  for (let attempt = 0; ; attempt++) {
    const code = randomCode();
    try {
      await f.setDoc(f.doc(db, 'games', code), {
        mode,
        status: 'waiting',
        players: { A: me, B: null },
        uids: [me.uid],
        state: JSON.parse(state),
        createdAt: f.serverTimestamp(),
        expireAt: f.Timestamp.fromMillis(Date.now() + GAME_LIFETIME_MS),
        leftBy: null,
      });
      return code;
    } catch (e) {
      if (attempt >= 4 || e.code !== 'permission-denied') throw e;
    }
  }
}

// Returns {"side"} or {"error": "not-found" | "full"} as JSON.
export async function joinGame(code, player) {
  const { f, db } = await firebase();
  const me = JSON.parse(player);
  const ref = f.doc(db, 'games', code);
  const snap = await f.getDoc(ref);
  if (!snap.exists()) return JSON.stringify({ error: 'not-found' });
  const game = snap.data();
  // Rejoining a game you're already in (after a reload, say) just picks it up again.
  if (game.players.A.uid === me.uid) return JSON.stringify({ side: 'A' });
  if (game.players.B?.uid === me.uid) return JSON.stringify({ side: 'B' });
  if (game.status !== 'waiting') return JSON.stringify({ error: 'full' });
  await f.updateDoc(ref, { 'players.B': me, uids: [...game.uids, me.uid], status: 'playing' });
  return JSON.stringify({ side: 'B' });
}

// Calls back with the game as JSON on every change, or null once it no longer exists.
export function watchGame(code, onChange, onError) {
  return listen(({ f, db }) =>
    f.onSnapshot(
      f.doc(db, 'games', code),
      (snap) => {
        if (!snap.exists()) return onChange(null);
        const { mode, status, players, state, leftBy } = snap.data();
        onChange(JSON.stringify({ code, mode, status, players, state, leftBy: leftBy ?? null }));
      },
      onError,
    ),
  );
}

export async function saveState(code, state) {
  const { f, db } = await firebase();
  await f.updateDoc(f.doc(db, 'games', code), { state: JSON.parse(state) });
}

// Leaving a game nobody else is in (still waiting, or the other player already left) deletes it;
// otherwise the other player is told you left.
export async function leaveGame(code, status, side) {
  const { f, db } = await firebase();
  const ref = f.doc(db, 'games', code);
  if (status === 'waiting' || status === 'left') await f.deleteDoc(ref);
  else await f.updateDoc(ref, { status: 'left', leftBy: side });
}

// ---- Browser features ----

// Light or dark, through the theme every Mati Mati project shares (theme/mati-theme.js).
export function toggleTheme() {
  return window.MatiTheme?.toggleTheme() ?? document.documentElement.dataset.theme ?? 'light';
}

export function copyText(text) {
  return navigator.clipboard ? navigator.clipboard.writeText(text) : Promise.reject(new Error('no clipboard'));
}

export const canShare = () => 'share' in navigator;

export function share(title, text, url) {
  return navigator.share({ title, text, url });
}

export const isTouch = () => window.matchMedia('(pointer: coarse)').matches;
