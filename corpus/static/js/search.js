// The dictionary page: runs the search (WebAssembly, crates/core) and shows
// the results. The state lives in the address, so any search can be shared:
// ?q=agua&letra=a&diccionario=mati-mati&tipo=s&macro=sur&variante=guerrero&frases=1
// lista=es or lista=en turns the list around: Spanish or English words first.
// inicio=1 shows a few words to start with instead of the whole list.
const config = JSON.parse(document.getElementById("config").textContent);
const en = document.documentElement.lang === "en";
const t = (es, english) => (en ? english : es);
const $ = (id) => document.getElementById(id);
const PAGE = 40;

const form = document.querySelector(".buscador");
const input = $("q");
const lists = [...document.querySelectorAll("[data-lista]")];
const state = { inicio: "", lista: "", q: "", letra: "", diccionario: "", tipo: "", macro: "", variante: "", frases: "" };
let dictionary = null;
let shown = 0;

function readAddress() {
  const params = new URLSearchParams(location.search);
  for (const k of Object.keys(state)) state[k] = params.get(k) ?? "";
  input.value = state.q;
  $("diccionario").value = state.diccionario;
  $("tipo").value = state.tipo;
  if ($("macro")) $("macro").value = state.macro;
  if ($("variante")) $("variante").value = state.variante;
  $("frases").checked = state.frases === "1";
}

function writeAddress(push) {
  const params = new URLSearchParams(Object.entries(state).filter(([, v]) => v));
  const url = location.pathname + (params.size ? `?${params}` : "");
  if (url === location.pathname + location.search) return;
  history[push ? "pushState" : "replaceState"](null, "", url);
}

// Languages without dialects have neither of their two filters.
// The sub-dialects of the chosen macro-dialect; all of them without one.
const subdialects = () =>
  [...($("variante")?.options ?? [])].filter((o) => o.value && (!state.macro || o.dataset.macro === state.macro));

const el = (tag, cls, text) => {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text != null) node.textContent = text;
  return node;
};

const wordLink = (r, cls) => {
  const a = el("a", cls);
  a.href = `${config.words}${r.id}/`;
  return a;
};
const headword = (r) => {
  const word = el("span", "lang", r.w);
  word.lang = config.code;
  return word;
};
// The macro-dialects that use a word or, without dialects, the materials that have it.
const places = (r) =>
  config.materials ? r.s.map((s) => config.materials[s]) : [...new Set(r.v.map((v) => config.macros[config.macroOf[v]]))];
const dialects = (r) => {
  const box = el("span", "resultado__dialectos");
  places(r).forEach((name) => box.append(el("span", "tag tag--soft", name)));
  return box;
};

// A Spanish or English word and the words that mean it.
function meaning(m) {
  const li = el("li", "significado");
  const title = el("p", "significado__palabra", m.g);
  title.lang = state.lista;
  const words = el("ul", "significado__palabras");
  m.words.forEach((r) => {
    const a = wordLink(r, "");
    a.append(headword(r));
    if (r.n) a.append(el("sup", "", r.n));
    a.append(el("span", "caption", places(r).join(", ")));
    const item = el("li");
    item.append(a);
    words.append(item);
  });
  li.append(title, words);
  return li;
}

function renderLetters() {
  const alphabet = state.lista ? [..."abcdefghijklmnopqrstuvwxyz"] : config.letters;
  $("letras").replaceChildren(
    ...alphabet.map((letter) => {
      const b = el("button", "chip", letter);
      b.type = "button";
      b.dataset.letra = letter;
      b.setAttribute("aria-pressed", String(letter === state.letra));
      return b;
    })
  );
}

const fold = (s) =>
  ` ${s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean).join(" ")} `;
// The phrase that has the words searched for, unless the word itself has them.
function found(r) {
  const q = fold(state.q);
  if (q.length < 5 || [r.w, ...r.es, ...(r.en ?? [])].some((s) => fold(s).includes(q))) return null;
  return r.x?.find((x) => x.some((s) => fold(s).includes(q)));
}

function result(r) {
  const li = el("li");
  const a = wordLink(r, "resultado");
  const head = el("span", "resultado__cabeza");
  head.append(headword(r));
  if (r.n) head.append(el("sup", "", r.n));
  head.append(el("span", "caption", r.p.map((p) => config.categories[p]).join(", ")));
  const es = r.es.slice(0, 3).join("; ");
  const english = (r.en ?? []).slice(0, 3).join("; ");
  const [first, second] = en && english ? [english, es] : [es, english];
  a.append(head, el("span", "resultado__es", first));
  if (second) a.append(el("span", "resultado__en caption", second));
  const phrase = found(r);
  if (phrase) {
    const line = el("span", "resultado__frase");
    const text = el("span", "lang", phrase[0]);
    text.lang = config.code;
    line.append(text, ` ${en ? phrase[2] : phrase[1]}`);
    a.append(line);
  }
  a.append(dialects(r));
  li.append(a);
  return li;
}

// The words to start with, in the language of the list.
function renderStart() {
  const gloss = state.lista || (en ? "en" : "es");
  for (const card of $("destacadas").querySelectorAll(".ficha")) {
    const [word, sense] = [card.querySelector(".lang"), card.querySelector("[data-es]")];
    sense.textContent = sense.dataset[gloss];
    sense.lang = gloss;
    sense.classList.toggle("ficha__primera", Boolean(state.lista));
    word.classList.toggle("ficha__segunda", Boolean(state.lista));
    card.prepend(state.lista ? sense : word);
  }
}

function show(more = false) {
  const start = state.inicio === "1";
  $("destacadas").hidden = !start;
  $("inicio").setAttribute("aria-pressed", String(start));
  if (start) renderStart();
  lists.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.lista === state.lista)));
  if (!more) renderLetters();
  const offered = subdialects();
  for (const o of $("variante")?.options ?? []) o.hidden = o.disabled = Boolean(o.value) && !offered.includes(o);
  const list = $("resultados");
  if (!more) {
    shown = 0;
    list.replaceChildren();
  }
  $("mas").hidden = true;
  $("conteo").textContent = "";
  if (start) return;
  if (!dictionary) {
    $("conteo").textContent = t("Abriendo el diccionario…", "Opening the dictionary…");
    return;
  }
  const variants = state.variante ? [state.variante] : state.macro ? subdialects().map((o) => o.value) : [];
  const sources = $("diccionario").selectedOptions[0]?.dataset.sources?.split(" ") ?? [];
  const filters = { letter: state.letra, pos: state.tipo, variants, sources, phrases: state.frases === "1" };
  const page = JSON.parse(dictionary.search(state.lista, state.q, JSON.stringify(filters), shown, PAGE));
  const firstNew = list.children.length;
  list.append(...page.items.map(state.lista ? meaning : result));
  shown += page.items.length;
  $("mas").hidden = shown >= page.total;
  if (more) list.children[firstNew]?.querySelector("a").focus();
  const n = page.total.toLocaleString(en ? "en" : "es-MX");
  $("conteo").textContent = page.total
    ? `${n} ${page.total === 1 ? t("palabra", "word") : t("palabras", "words")}`
    : t(
        `No encontramos «${state.q}» con estos filtros. Prueba con otra ortografía o búscala en español.`,
        `We found nothing for "${state.q}" with these filters. Try another spelling, or search in English or Spanish.`
      );
}

function change(values, push = true) {
  // Any search or filter goes back to the whole list.
  Object.assign(state, "lista" in values ? {} : { inicio: "" }, values);
  writeAddress(push);
  show();
}

let wait;
input.addEventListener("input", () => {
  clearTimeout(wait);
  wait = setTimeout(() => change({ q: input.value.trim() }, false), 120);
});
form.addEventListener("submit", (ev) => {
  ev.preventDefault();
  clearTimeout(wait);
  change({ q: input.value.trim() });
  $("explorar").scrollIntoView({ block: "start" });
});
document.querySelector(".prueba").addEventListener("click", (ev) => {
  const a = ev.target.closest("a");
  if (!a || ev.ctrlKey || ev.metaKey || ev.shiftKey) return;
  ev.preventDefault();
  input.value = a.textContent;
  change({ q: a.textContent });
});
$("letras").addEventListener("click", (ev) => {
  const letter = ev.target.closest("[data-letra]")?.dataset.letra;
  if (!letter) return;
  change({ letra: state.letra === letter ? "" : letter });
  $("letras").querySelector(`[data-letra="${letter}"]`).focus({ preventScroll: true });
});
// Each language has its own alphabet, so the letter starts over.
lists.forEach((b) => b.addEventListener("click", () => change({ lista: b.dataset.lista, letra: "" })));
$("diccionario").addEventListener("change", (ev) => change({ diccionario: ev.target.value }));
$("inicio").addEventListener("click", () => change({ inicio: state.inicio ? "" : "1" }));
$("tipo").addEventListener("change", (ev) => change({ tipo: ev.target.value }));
$("macro")?.addEventListener("change", (ev) => {
  $("variante").value = "";
  change({ macro: ev.target.value, variante: "" });
});
$("variante")?.addEventListener("change", (ev) => change({ variante: ev.target.value }));
$("frases").addEventListener("change", (ev) => change({ frases: ev.target.checked ? "1" : "" }));
$("mas").addEventListener("click", () => show(true));
window.addEventListener("popstate", () => {
  readAddress();
  show();
});

readAddress();
show();
try {
  const [wasm, index] = await Promise.all([
    import(config.wasm).then(async (m) => (await m.default({ module_or_path: config.wasmFile }), m)),
    fetch(config.index).then((r) => (r.ok ? r.text() : Promise.reject(new Error(r.status)))),
  ]);
  dictionary = new wasm.Dictionary(index, config.code);
  show();
} catch (error) {
  console.error(error);
  $("conteo").textContent = t(
    "No pudimos abrir el diccionario. Revisa tu conexión y vuelve a cargar la página.",
    "We could not open the dictionary. Check your connection and reload the page."
  );
}
