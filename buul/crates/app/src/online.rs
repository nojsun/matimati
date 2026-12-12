//! The online game this browser is in: created or joined with a 6-digit code and watched live.
//! It's remembered across reloads (buul.online) so a player can come back.

use crate::{bridge, store};
use buul_core::game::{GameState, Mode, Player};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const STORAGE_KEY: &str = "buul.online";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub code: String,
    pub side: Player,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OnlinePlayer {
    pub uid: String,
    pub nickname: String,
    /// Their piece colour; checked when shown, since anyone could write anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Players {
    #[serde(rename = "A")]
    pub a: OnlinePlayer,
    #[serde(rename = "B")]
    pub b: Option<OnlinePlayer>,
}

impl Players {
    pub fn get(&self, p: Player) -> Option<&OnlinePlayer> {
        match p {
            Player::A => Some(&self.a),
            Player::B => self.b.as_ref(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineGame {
    pub code: String,
    pub mode: Mode,
    /// waiting, playing, or left: one player has left; the game is deleted when the other leaves too.
    pub status: String,
    pub players: Players,
    pub state: GameState,
    #[serde(default)]
    pub left_by: Option<Player>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum JoinResult {
    Side { side: Player },
    Error { error: String },
}

/// Firebase errors when creating or joining a game.
pub fn online_error(code: &str) -> &'static str {
    match code {
        "auth/admin-restricted-operation" | "auth/operation-not-allowed" => "guests-disabled",
        _ => "connection",
    }
}

pub fn format_code(code: &str) -> String {
    if code.len() == 6 { format!("{}-{}", &code[..3], &code[3..]) } else { code.to_string() }
}

pub fn invite_link(code: &str) -> String {
    let loc = web_sys::window().unwrap().location();
    format!("{}{}?join={code}", loc.origin().unwrap_or_default(), loc.pathname().unwrap_or_default())
}

#[derive(Clone, Copy)]
pub struct Online {
    pub session: RwSignal<Option<Session>>,
    pub game: RwSignal<Option<OnlineGame>>,
    stop: StoredValue<Option<js_sys::Function>, LocalStorage>,
    /// Bumped on every new watch, so callbacks from an old one are ignored.
    watch_id: StoredValue<u32>,
}

impl Online {
    /// Follows the game while both the session and the player (`uid`) are known.
    pub fn new(uid: Signal<Option<String>>) -> Self {
        let session = store::get(STORAGE_KEY).and_then(|s| serde_json::from_str(&s).ok());
        let online = Online {
            session: RwSignal::new(session),
            game: RwSignal::new(None),
            stop: StoredValue::new_local(None),
            watch_id: StoredValue::new(0),
        };

        // Once per visit, tidy away this player's games that are over two days old.
        let cleaned = StoredValue::new(false);
        Effect::new(move |_| {
            let Some(uid) = uid.get() else { return };
            if cleaned.get_value() {
                return;
            }
            cleaned.set_value(true);
            let keep = online.session.get_untracked().map(|s| s.code);
            spawn_local(async move {
                let _ = bridge::clean_up_games(&uid, keep, false).await;
            });
        });

        let watched = Memo::new(move |_| match (online.session.get(), uid.get()) {
            (Some(s), Some(_)) => Some(s.code),
            _ => None,
        });
        Effect::new(move |_| {
            let code = watched.get();
            online.unwatch();
            if let Some(code) = code {
                online.watch(&code);
            }
        });
        online
    }

    fn unwatch(&self) {
        self.watch_id.update_value(|n| *n += 1);
        if let Some(stop) = self.stop.try_update_value(Option::take).flatten() {
            let _ = stop.call0(&JsValue::NULL);
        }
    }

    fn watch(self, code: &str) {
        let id = self.watch_id.get_value();
        let current = move || self.watch_id.get_value() == id;
        let on_change = Closure::<dyn FnMut(JsValue)>::new(move |game: JsValue| {
            if !current() {
                return;
            }
            match game.as_string().map(|g| serde_json::from_str::<OnlineGame>(&g)) {
                // The game was deleted (the other player cancelled or both left).
                None => self.change_session(None),
                Some(Ok(game)) => self.game.set(Some(game)),
                Some(Err(e)) => web_sys::console::error_1(&format!("Buul: unreadable game: {e}").into()),
            }
        });
        let on_error = Closure::<dyn FnMut(JsValue)>::new(move |_: JsValue| {
            // Not allowed to read it any more (e.g. it ended and was replaced): forget it.
            if current() {
                self.change_session(None);
            }
        });
        let stop = bridge::watch_game(code, &on_change.into_js_value(), &on_error.into_js_value());
        self.stop.set_value(Some(stop));
    }

    fn change_session(&self, next: Option<Session>) {
        match &next {
            Some(s) => store::set(STORAGE_KEY, &serde_json::to_string(s).unwrap()),
            None => store::remove(STORAGE_KEY),
        }
        if next.is_none() {
            self.game.set(None);
        }
        self.session.set(next);
    }

    pub async fn create(self, mode: Mode, player: &OnlinePlayer) -> Result<(), bridge::JsError> {
        let state = serde_json::to_string(&GameState::new(mode)).unwrap();
        let code = bridge::create_game(mode.id(), &serde_json::to_string(player).unwrap(), &state).await?;
        self.change_session(Some(Session { code, side: Player::A }));
        Ok(())
    }

    /// Joins with a 6-digit code; `Ok(Some(problem))` when the game can't be joined.
    pub async fn join(self, code: &str, player: &OnlinePlayer) -> Result<Option<String>, bridge::JsError> {
        let result = bridge::join_game(code, &serde_json::to_string(player).unwrap()).await?;
        match serde_json::from_str::<JoinResult>(&result) {
            Ok(JoinResult::Side { side }) => {
                self.change_session(Some(Session { code: code.to_string(), side }));
                Ok(None)
            }
            Ok(JoinResult::Error { error }) => Ok(Some(error)),
            Err(_) => Ok(Some("connection".into())),
        }
    }

    /// Shows the move straight away, then saves it for the other player.
    pub fn save_state(self, state: GameState) {
        let Some(session) = self.session.get_untracked() else { return };
        if self.game.get_untracked().is_none() {
            return;
        }
        let json = serde_json::to_string(&state).unwrap();
        self.game.update(|g| {
            if let Some(g) = g {
                g.state = state;
            }
        });
        spawn_local(async move {
            let _ = bridge::save_state(&session.code, &json).await;
        });
    }

    pub async fn leave(self) {
        let current = self.game.get_untracked();
        let side = self.session.get_untracked().map(|s| s.side);
        self.change_session(None);
        if let (Some(game), Some(side)) = (current, side) {
            let _ = bridge::leave_game(&game.code, &game.status, side.letter()).await;
        }
    }

    pub fn leave_now(self) {
        spawn_local(self.leave());
    }
}
