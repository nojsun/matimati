//! The HTML of every page.

use std::{collections::HashMap, fmt::Write, fs, path::Path};

use coniugatio_core::Engine;
use corpus_core::{
    entry::{Entry, Example, Text},
    spelling::Language,
};
use serde_json::Value;

const EMAIL: &str = "matimati.info@gmail.com";
const KOFI: &str = "https://ko-fi.com/suondilut";
const INSTAGRAM: &str = "https://www.instagram.com/matidemati";

/// From this many sub-dialects on, a word is said to belong to its
/// macro-dialects instead of listing every sub-dialect first.
const WIDESPREAD: usize = 3;

/// The page about the language, beside its words. No word can take this
/// name: none of these languages has a c without h.
pub const ABOUT: &str = "acerca";

#[derive(Clone, Copy, PartialEq)]
pub enum Locale {
    Es,
    En,
}

impl Locale {
    pub fn folder(self) -> &'static str {
        self.t("", "en")
    }

    /// The Spanish or the English text.
    fn t<'a>(self, es: &'a str, en: &'a str) -> &'a str {
        if self == Locale::Es { es } else { en }
    }

    fn code(self) -> &'static str {
        self.t("es", "en")
    }

    /// The text of a JSON object `{"es": …, "en": …}`.
    fn of(self, v: &Value) -> &str {
        v[self.code()].as_str().unwrap_or("")
    }
}

/// Escapes text for HTML, attributes included.
fn h(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Percent-encodes a query value.
fn q(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.".contains(&b) {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// One language of Corpus, with all its words.
pub struct Dictionary {
    pub slug: String,
    pub spelling: Language,
    pub entries: Vec<Entry>,
    language: Value,
    sources: Value,
    /// The language, its spelling and its dialects, explained.
    about: Value,
    by_id: HashMap<String, usize>,
    conjugators: Vec<Conjugator>,
}

/// The conjugator of a dialect.
struct Conjugator {
    variant: String,
    page: String,
    engine: Engine,
    /// The verbs it knows by heart.
    known: Vec<String>,
}

fn find<'a>(list: &'a Value, id: &str) -> &'a Value {
    list.as_array().and_then(|l| l.iter().find(|v| v["id"] == id)).unwrap_or(&Value::Null)
}

impl Dictionary {
    pub fn new(
        slug: &str,
        spelling: Language,
        entries: Vec<Entry>,
        language: Value,
        sources: Value,
        about: Value,
        verbs: &Path,
    ) -> Result<Self, String> {
        let mut conjugators = Vec::new();
        for v in language["variants"].as_array().into_iter().flatten() {
            if let Some(page) = v["conjugator"].as_str() {
                let file = verbs.join(format!("{page}.json"));
                let text = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
                let mut data: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
                let known = data["conjugation"]["lexicon"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v["entry"].as_str().map(String::from))
                    .collect();
                let engine = serde_json::from_value(data["conjugation"].take()).map_err(|e| format!("{page}: {e}"))?;
                conjugators.push(Conjugator { variant: v["id"].as_str().unwrap_or("").into(), page: page.into(), engine, known });
            }
        }
        let by_id: HashMap<String, usize> = entries.iter().enumerate().map(|(i, e)| (e.id.clone(), i)).collect();
        if by_id.contains_key(ABOUT) {
            return Err(format!("a word is called {ABOUT}, like the page about the language"));
        }
        Ok(Dictionary { slug: slug.into(), spelling, entries, language, sources, about, by_id, conjugators })
    }

    fn get(&self, id: &str) -> Option<&Entry> {
        self.by_id.get(id).map(|i| &self.entries[*i])
    }

    fn variant(&self, id: &str) -> &Value {
        find(&self.language["variants"], id)
    }

    /// The short name of a sub-dialect, for labels.
    fn short(&self, l: Locale, id: &str) -> &str {
        let v = self.variant(id);
        v["short"].as_str().unwrap_or_else(|| l.of(v))
    }

    fn category(&self, id: &str) -> &Value {
        find(&self.language["categories"], id)
    }

    /// A text of `ui` in `language.json`: what each dictionary says of its language.
    fn ui(&self, l: Locale, key: &str) -> &str {
        l.of(&self.language["ui"][key])
    }

    fn code(&self) -> &str {
        self.language["code"].as_str().unwrap_or("")
    }

    /// Without dialects, a word is described by the materials that have it.
    fn has_dialects(&self) -> bool {
        self.language["macrodialects"].as_array().is_some_and(|m| !m.is_empty())
    }

    /// The conjugator pages that can conjugate this verb: (dialect, page, form).
    fn conjugations<'a>(&'a self, e: &'a Entry) -> Vec<(&'a str, &'a str, &'a str)> {
        if !e.is_verb() || e.word.contains(' ') {
            return Vec::new();
        }
        if self.spelling == Language::Wixarika {
            // Its conjugator needs the prefixes of each verb, so only the ones it knows have a link.
            let known = |c: &&Conjugator| e.conj.as_ref().is_some_and(|v| c.known.contains(v));
            return self
                .conjugators
                .iter()
                .filter(known)
                .filter_map(|c| Some((c.variant.as_str(), c.page.as_str(), e.conj.as_deref()?)))
                .collect();
        }
        self.conjugators
            .iter()
            .filter(|c| self.spelling != Language::Maya || c.known.contains(&e.word) || maya_class_is_clear(e))
            .filter_map(|Conjugator { variant, page, engine, .. }| {
                let own = e.forms.iter().find(|f| f.v == *variant).map(|f| f.f.as_str());
                // Every verb can go to the central conjugator, with its headword.
                let form = if variant == "centro" { own.unwrap_or(&e.word) } else { own? };
                engine.conjugate(form).is_ok().then_some((variant.as_str(), page.as_str(), form))
            })
            .collect()
    }
}

/// The Maya conjugator tells the kind of verb by its ending. Any other verb
/// could be read as the wrong kind, so it gets no link.
fn maya_class_is_clear(e: &Entry) -> bool {
    let letters: Vec<char> = corpus_core::spelling::fold(&e.word).chars().collect();
    // wenel, k'uchul, p'áatal: the vowel of the root, repeated, and l.
    let repeats = matches!(letters[..], [.., v, 'l'] if "aeiou".contains(v)
        && letters[..letters.len() - 2].iter().rev().find(|c| "aeiou".contains(**c)) == Some(&v));
    let positional = e.word.ends_with("tal") && !e.word.ends_with("ta'al");
    (e.has_pos("vt") && e.word.ends_with("ik"))
        || (e.has_pos("vp") && positional)
        || ((e.has_pos("vi") || e.has_pos("vm")) && repeats && !e.word.ends_with("ta'al") && !e.word.ends_with("tal"))
}

pub struct Site {
    /// Address of Corpus, with slashes at both ends.
    pub base: String,
    pub version: String,
}

const MOON: &str = r#"<svg class="icon-moon" viewBox="0 0 24 24" aria-hidden="true"><path d="M20 14.5A8 8 0 0 1 9.5 4 8 8 0 1 0 20 14.5z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/></svg>"#;
const SUN: &str = r#"<svg class="icon-sun" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>"#;
const LENS: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6.5" fill="none" stroke="currentColor" stroke-width="2.4"/><path d="M15.5 15.5 21 21" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/></svg>"#;

struct Page<'a> {
    title: String,
    description: String,
    /// The page inside its language folder: "", "nahuatl/", "nahuatl/kalli/".
    path: String,
    body: String,
    script: bool,
    dictionary: Option<&'a Dictionary>,
}

impl Site {
    fn url(&self, l: Locale, path: &str) -> String {
        let folder = l.t("", "en/");
        format!("{}{folder}{path}", self.base)
    }

    /// The Mati Mati site or one of its projects, next to Corpus.
    fn mati(&self, path: &str) -> String {
        let parent = self.base.trim_end_matches('/').rsplit_once('/').map_or("", |(p, _)| p);
        format!("{parent}/{path}")
    }

    fn render(&self, l: Locale, p: Page) -> String {
        let (b, v) = (&self.base, &self.version);
        let other = if l == Locale::Es { Locale::En } else { Locale::Es };
        let langs = [Locale::Es, Locale::En]
            .map(|x| {
                let label = x.t("ES", "EN");
                if x == l {
                    format!(r#"<span aria-current="true" lang="{}">{label}</span>"#, x.code())
                } else {
                    format!(
                        r#"<a href="{}" hreflang="{c}" lang="{c}" data-lang><span aria-hidden="true">{label}</span><span class="visually-hidden">{}</span></a>"#,
                        self.url(x, &p.path),
                        x.t("Español", "English"),
                        c = x.code()
                    )
                }
            })
            .concat();
        let here = |cond: bool| if cond { r#" aria-current="page""# } else { "" };
        let script = if p.script {
            format!(r#"<script type="module" src="{b}static/js/search.js?v={v}"></script>"#)
        } else {
            String::new()
        };
        let main_site = self.mati(l.t("", "en/"));
        let credit = p.dictionary.map(|d| format!(
            r#"<div class="footer-col"><h2>{}</h2><p class="caption">{}</p></div>"#,
            l.t("Fuentes", "Sources"),
            d.ui(l, "credit"),
        )).unwrap_or_default();
        format!(
            r##"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<script src="{b}theme/mati-theme.js?v={v}"></script>
<title>{title}</title>
<meta name="description" content="{description}">
<meta name="author" content="Mati Mati">
<meta name="theme-color" content="#FFF9F5">
<meta property="og:site_name" content="Mati Mati">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<link rel="alternate" hreflang="{other}" href="{alternate}">
<link rel="icon" href="{b}theme/img/favicon.svg" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Fredoka:wght@600;700&family=Nunito+Sans:wght@400;700&family=Noto+Sans:wght@400;700&display=swap">
<link rel="stylesheet" href="{b}theme/mati-theme.css?v={v}">
<link rel="stylesheet" href="{b}theme/mati-base.css?v={v}">
<link rel="stylesheet" href="{b}static/css/corpus.css?v={v}">
<script defer src="{b}static/js/page.js?v={v}"></script>{script}
</head>
<body>
<a class="skip-link" href="#contenido">{skip}</a>
<header class="hud"><div class="wrap hud__bar">
<a class="brand pill pill--panel" href="{home}"><span class="mati-logo logo" aria-hidden="true"></span><span>Corpus</span></a>
<nav class="pill-group hud__nav" aria-label="{nav}"><ul>
<li><a href="{home}"{at_languages}>{languages_name}</a></li>
<li><a href="{conjugator}">{conjugator_label}</a></li>
<li><a href="{main_site}">Mati Mati</a></li>
</ul></nav>
<div class="hud__end">
<button type="button" class="pill pill--panel pill--icon theme-toggle" data-theme-toggle aria-label="{theme}" title="{theme}">{MOON}{SUN}</button>
<nav class="pill-group langs" aria-label="{languages}">{langs}</nav>
<a class="pill pill--kofi" href="{KOFI}" target="_blank" rel="noopener">{donate}</a>
</div>
</div></header>
<main id="contenido" tabindex="-1">
{body}
</main>
<footer class="site-footer"><div class="wrap">
<div class="footer-card">
<div class="footer-brand"><a class="brand" href="{main_site}"><span class="mati-logo logo" aria-hidden="true"></span><span>Mati Mati</span></a><p>{motto}</p></div>
<div class="footer-col"><h2>{contact}</h2><ul class="footer-links"><li><a href="mailto:{EMAIL}">{EMAIL}</a></li><li><a href="{INSTAGRAM}" rel="noopener">@matidemati</a></li></ul></div>
{credit}
</div>
</div></footer>
</body>
</html>
"##,
            lang = l.code(),
            other = other.code(),
            alternate = self.url(other, &p.path),
            title = h(&p.title),
            description = h(&p.description),
            home = self.url(l, ""),
            languages_name = l.t("Lenguas", "Languages"),
            at_languages = here(p.path.is_empty()),
            conjugator = self.mati(l.t("conjugator/", "conjugator/en/")),
            conjugator_label = l.t("Conjugador", "Conjugator"),
            nav = l.t("Principal", "Main"),
            skip = l.t("Ir al contenido", "Skip to content"),
            theme = l.t("Cambiar entre modo claro y oscuro", "Switch between light and dark mode"),
            languages = l.t("Idioma", "Language"),
            donate = l.t("Dona", "Donate"),
            motto = l.t("Aprende, preserva y comparte lenguas indígenas.", "Learn, preserve and share Indigenous languages."),
            contact = l.t("Correcciones y palabras nuevas", "Corrections and new words"),
            body = p.body,
        )
    }

    /// The search box. On word pages it leads to the dictionary.
    fn search_box(&self, l: Locale, d: &Dictionary, class: &str) -> String {
        format!(
            r#"<form class="buscador {class}" role="search" action="{}" method="get">
<label class="visually-hidden" for="q">{}</label>
<input id="q" name="q" type="search" placeholder="{}" autocomplete="off" autocapitalize="off" spellcheck="false" enterkeyhint="search">
<button class="pill" type="submit">{LENS}<span>{}</span></button>
</form>"#,
            self.url(l, &format!("{}/", d.slug)),
            h(d.ui(l, "search")),
            h(d.ui(l, "placeholder")),
            l.t("Buscar", "Search"),
        )
    }

    pub fn home(&self, l: Locale, dictionaries: &[Dictionary]) -> String {
        let mut cards = String::new();
        for d in dictionaries {
            let _ = write!(
                cards,
                r#"<li><a class="lengua" href="{}"><span class="lengua__nombre lang" lang="{}">{}</span><strong>{}</strong><span class="caption">{} {}</span></a></li>"#,
                self.url(l, &format!("{}/", d.slug)),
                d.code(),
                h(d.language["endonym"].as_str().unwrap_or("")),
                h(l.of(&d.language["name"])),
                thousands(d.entries.len(), l),
                l.t("palabras", "words"),
            );
        }
        let body = format!(
            r#"<section class="wrap portada"><div class="portada__caja patron">
<h1>Corpus</h1>
<p class="lead">{}</p>
</div>
<ul class="lenguas">{cards}<li><div class="lengua lengua--pronto"><span class="lengua__nombre">{}</span><strong>{}</strong><span class="caption">{}</span></div></li></ul>
</section>"#,
            l.t(
                "Diccionarios en línea de lenguas indígenas: cada palabra con sus traducciones, sus dialectos, su uso y frases reales.",
                "Online dictionaries of Indigenous languages: every word with its translations, dialects, use and real phrases."
            ),
            l.t("Más lenguas", "More languages"),
            l.t("Más adelante", "Later on"),
            l.t("Vamos a sumar muchas otras.", "We will add many others."),
        );
        self.render(l, Page {
            title: l.t("Corpus · Diccionarios de Mati Mati", "Corpus · Mati Mati dictionaries").into(),
            description: l.t("Diccionarios en línea de lenguas indígenas, con sus dialectos, su uso y frases.", "Online dictionaries of Indigenous languages, with dialects, use and phrases.").into(),
            path: String::new(),
            body,
            script: false,
            dictionary: None,
        })
    }

    pub fn dictionary(&self, l: Locale, d: &Dictionary) -> String {
        let here = self.url(l, &format!("{}/", d.slug));
        let strings = |key: &str| words(&d.language[key]);
        let tries: String = strings("try").iter().map(|w| format!(r#"<a class="chip" href="{here}?q={}">{}</a>"#, q(w), h(w))).collect();
        // The language → Spanish, or the other way round.
        let lists: String = [("", d.ui(l, "list")), ("es", l.t("Español", "Spanish")), ("en", l.t("Inglés", "English"))]
            .map(|(id, name)| format!(r#"<button type="button" class="chip" data-lista="{id}" aria-pressed="{}">{name}</button>"#, id.is_empty()))
            .concat();
        let start = format!(r#"<button type="button" class="chip" id="inicio" aria-pressed="false">{}</button>"#, l.t("Para empezar", "Start here"));
        // Only what the dictionary already has words for.
        let list = |key: &str| d.language[key].as_array().into_iter().flatten();
        let id = |v: &Value| v["id"].as_str().unwrap_or("").to_string();
        let option = |v: &Value| format!(r#"<option value="{}">{}</option>"#, h(&id(v)), h(l.of(v)));
        let categories: String = list("categories").filter(|v| id(v) != "v" && d.entries.iter().any(|e| e.has_pos(&id(v)))).map(option).collect();
        let used: Vec<&Value> =
            list("variants").filter(|v| d.entries.iter().any(|e| e.forms.iter().any(|f| f.v == id(v)))).collect();
        let macros: String =
            list("macrodialects").filter(|m| used.iter().any(|v| v["macro"] == m["id"])).map(option).collect();
        let variants: String = used
            .iter()
            .map(|v| format!(r#"<option value="{}" data-macro="{}">{}</option>"#, h(&id(v)), v["macro"].as_str().unwrap_or(""), h(l.of(v))))
            .collect();
        let dictionaries: String = list("dictionaries")
            .map(|v| format!(r#"<option value="{}" data-sources="{}">{}</option>"#, h(&id(v)), h(&words(&v["sources"]).join(" ")), h(l.of(v))))
            .collect();
        let featured: String = strings("featured")
            .iter()
            .filter_map(|w| d.entries.iter().find(|e| e.word == *w))
            .map(|e| {
                format!(
                    r#"<li><a class="ficha" href="{here}{}/"><span class="lang" lang="{code}">{}</span><span data-es="{es}" data-en="{}">{}</span></a></li>"#,
                    e.id,
                    h(&e.word),
                    h(meaning(Locale::En, &e.senses[0])),
                    h(meaning(l, &e.senses[0])),
                    es = h(&e.senses[0].es),
                    code = d.code(),
                )
            })
            .collect();
        // Names the results list shows, for search.js.
        let names = |key: &str| -> serde_json::Map<String, Value> {
            d.language[key].as_array().into_iter().flatten().map(|v| (v["id"].as_str().unwrap_or("").into(), l.of(v).into())).collect()
        };
        let materials: serde_json::Map<String, Value> =
            d.sources.as_object().into_iter().flatten().map(|(id, s)| (id.clone(), s["short"].clone())).collect();
        let config = serde_json::json!({
            "index": format!("{}{}/index.json?v={}", self.base, d.slug, self.version),
            "wasm": format!("{}pkg/corpus_wasm.js?v={}", self.base, self.version),
            "wasmFile": format!("{}pkg/corpus_wasm_bg.wasm?v={}", self.base, self.version),
            "words": here,
            "code": d.code(),
            "letters": strings("letters"),
            "macros": names("macrodialects"),
            "macroOf": list("variants").map(|v| (id(v), v["macro"].clone())).collect::<serde_json::Map<_, _>>(),
            "categories": names("categories"),
            // Without dialects, results are tagged with the materials that have them.
            "materials": if d.has_dialects() { Value::Null } else { Value::Object(materials) },
        });
        let filter = |id: &str, label: &str, options: &str| {
            format!(r#"<label><span>{label}</span><select id="{id}"><option value="">{}</option>{options}</select></label>"#, l.t("Todos", "All"))
        };
        let dialects = if d.has_dialects() {
            filter("macro", l.t("Macro-dialecto", "Macro-dialect"), &macros) + &filter("variante", l.t("Sub-dialecto", "Sub-dialect"), &variants)
        } else {
            String::new()
        };
        let body = format!(
            r#"<section class="wrap portada"><div class="portada__caja patron">
<p class="tag">Corpus</p>
<h1>{title}</h1>
<p class="lead">{lead}</p>
{search}
<p class="prueba"><span>{try_label}</span>{tries}</p>
<a class="pill" href="{about}">{about_label} <span aria-hidden="true">→</span></a>
</div></section>
<section class="wrap explorar" id="explorar" aria-label="{results}">
<div class="lista" role="group" aria-labelledby="lista"><span id="lista">{list_label}</span>{lists}{start}</div>
<div class="letras" id="letras" role="group" aria-label="{letters_label}"></div>
<div class="filtros">
{dictionary}{category}{dialects}
<label class="filtros__frases"><input type="checkbox" id="frases"> <span>{with_phrases}</span></label>
</div>
<p class="conteo" id="conteo" role="status"></p>
<ul class="resultados" id="resultados"></ul>
<p class="mas"><button type="button" class="pill pill--soft" id="mas" hidden>{more}</button></p>
<noscript><p>{noscript}</p></noscript>
<ul class="fichas" id="destacadas">{featured}</ul>
</section>
<script type="application/json" id="config">{config}</script>"#,
            title = h(d.ui(l, "title")),
            lead = h(&d.ui(l, "lead").replace("{n}", &thousands(d.entries.len(), l))),
            search = self.search_box(l, d, ""),
            try_label = l.t("Prueba con", "Try"),
            about = self.url(l, &format!("{}/{ABOUT}/", d.slug)),
            about_label = h(d.ui(l, "about")),
            results = l.t("Palabras", "Words"),
            list_label = l.t("Ver palabras en", "Show words in"),
            letters_label = l.t("Palabras por letra", "Words by letter"),
            dictionary = filter("diccionario", h(d.ui(l, "material")).as_str(), &dictionaries),
            category = filter("tipo", l.t("Tipo", "Type"), &format!(r#"<option value="v">{}</option>{categories}"#, l.t("todos los verbos", "all verbs"))),
            with_phrases = l.t("Solo con frases", "Only with phrases"),
            more = l.t("Ver más palabras", "Show more words"),
            noscript = l.t("El buscador necesita JavaScript.", "The search needs JavaScript."),
            config = config.to_string().replace("</", "<\\/"),
        );
        self.render(l, Page {
            title: d.ui(l, "page_title").into(),
            description: d.ui(l, "page_description").into(),
            path: format!("{}/", d.slug),
            body,
            script: true,
            dictionary: Some(d),
        })
    }

    /// What the language is, how we write it and its dialects or materials.
    pub fn about(&self, l: Locale, d: &Dictionary) -> String {
        let code = d.code();
        let list = |v: &'_ Value| v.as_array().cloned().unwrap_or_default();
        let mut index = String::new();
        let mut sections = String::new();
        for s in list(&d.about["sections"]) {
            let (id, title) = (s["id"].as_str().unwrap_or(""), h(l.of(&s["title"])));
            let _ = write!(index, r##"<a class="chip" href="#{id}">{title}</a>"##);
            let mut inner = String::new();
            for b in list(&s["blocks"]) {
                if b["p"].is_object() {
                    let _ = write!(inner, "<p>{}</p>", h(l.of(&b["p"])));
                } else if b["h"].is_object() {
                    let _ = write!(inner, "<h3>{}</h3>", h(l.of(&b["h"])));
                } else if b["list"].is_object() {
                    let items: String = words(&b["list"][l.code()]).iter().map(|t| format!("<li>{}</li>", h(t))).collect();
                    let _ = write!(inner, "<ul>{items}</ul>");
                } else if b["words"].is_array() {
                    // Each word leads to its page, when it has one.
                    let items: String = list(&b["words"])
                        .iter()
                        .map(|w| {
                            let word = w["word"].as_str().unwrap_or("");
                            let text = format!(r#"<span class="lang" lang="{code}">{}</span><span>{}</span>"#, h(word), h(l.of(w)));
                            match d.entries.iter().find(|e| e.word == word) {
                                Some(e) => format!(r#"<li><a class="ficha" href="{}">{text}</a></li>"#, self.url(l, &format!("{}/{}/", d.slug, e.id))),
                                None => format!(r#"<li><div class="ficha">{text}</div></li>"#),
                            }
                        })
                        .collect();
                    let _ = write!(inner, r#"<ul class="fichas">{items}</ul>"#);
                } else if b["table"].is_object() {
                    let t = &b["table"];
                    let own: Vec<usize> = list(&t["lang"]).iter().filter_map(|n| n.as_u64()).map(|n| n as usize).collect();
                    let head: String = words(&t["head"][l.code()]).iter().map(|c| format!(r#"<th scope="col">{}</th>"#, h(c))).collect();
                    let rows: String = list(&t["rows"])
                        .iter()
                        .map(|r| {
                            let cells: String = words(&r[l.code()])
                                .iter()
                                .enumerate()
                                .map(|(i, c)| if own.contains(&i) { format!("<td><strong>{}</strong></td>", h(c)) } else { format!("<td>{}</td>", h(c)) })
                                .collect();
                            format!("<tr>{cells}</tr>")
                        })
                        .collect();
                    let _ = write!(inner, r#"<div class="tabla"><table><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table></div>"#);
                } else if b["macrodialects"] == true {
                    inner += &self.macrodialects(l, d);
                }
            }
            let _ = write!(sections, r#"<section class="dato" aria-labelledby="{id}"><h2 id="{id}">{title}</h2>{inner}</section>"#);
        }
        let title = l.of(&d.about["title"]);
        let lead = l.of(&d.about["lead"]);
        let body = format!(
            r#"<div class="wrap wrap--palabra">
<nav class="regreso" aria-label="{crumbs}"><a class="chip chip--soft" href="{back}">← {back_label}</a>{search}</nav>
<article class="palabra acerca">
<header class="palabra__cabeza patron"><h1>{title}</h1><p class="lead">{lead}</p></header>
<nav class="prueba" aria-label="{contents}">{index}</nav>
{sections}
<footer class="palabra__pie caption"><p>{sources}</p></footer>
</article>
</div>"#,
            crumbs = l.t("Volver y buscar", "Back and search"),
            back = self.url(l, &format!("{}/", d.slug)),
            back_label = l.t("Diccionario", "Dictionary"),
            search = self.search_box(l, d, "buscador--corto"),
            contents = l.t("En esta página", "On this page"),
            title = h(title),
            lead = h(lead),
            sources = h(l.of(&d.about["sources"])),
        );
        self.render(l, Page {
            title: format!("{title} · Corpus"),
            description: lead.into(),
            path: format!("{}/{ABOUT}/", d.slug),
            body,
            script: false,
            dictionary: Some(d),
        })
    }

    /// The macro-dialects by historical branch, each with its sub-dialects.
    fn macrodialects(&self, l: Locale, d: &Dictionary) -> String {
        let mut out = String::new();
        for branch in ["occidental", "oriental"] {
            let mut cards = String::new();
            for m in d.language["macrodialects"].as_array().into_iter().flatten().filter(|m| m["branch"] == branch) {
                let items: String = d.about["subdialects"][m["id"].as_str().unwrap_or("")]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|s| {
                        let part = |i: usize| s[i].as_str().unwrap_or("");
                        let iso = if part(0).is_empty() { String::new() } else { format!(r#" <span class="caption">{}</span>"#, h(part(0))) };
                        format!("<li>{}{iso}</li>", h(l.t(part(1), part(2))))
                    })
                    .collect();
                let _ = write!(cards, r#"<li class="rama__macro"><h4>{}</h4><ul>{items}</ul></li>"#, h(l.of(m)));
            }
            let _ = write!(out, r#"<div class="rama"><h3>{}</h3><ul class="rama__lista">{cards}</ul></div>"#, h(l.of(&d.about["branches"][branch])));
        }
        out
    }

    pub fn word(&self, l: Locale, d: &Dictionary, e: &Entry) -> String {
        let code = d.code();
        let section = |id: &str, title: &str, inner: &str| {
            format!(r#"<section class="dato dato--{id}" aria-labelledby="{id}"><h2 id="{id}">{title}</h2>{inner}</section>"#)
        };

        let tags: String = e
            .pos
            .iter()
            .map(|p| format!(r#"<li class="tag tag--soft">{}</li>"#, h(l.of(d.category(p)))))
            .collect();
        let number = e.n.map(|n| format!(r#"<sup>{n}</sup>"#)).unwrap_or_default();

        // One row for each meaning: Spanish on the left, its English on the right.
        let many = e.senses.len() > 1;
        let rows: String = e
            .senses
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let number = if many { format!(r#"<th scope="row">{}.</th>"#, i + 1) } else { String::new() };
                let en = s.en.as_deref().map_or_else(
                    || format!(r#"<td class="pendiente">{}</td>"#, l.t("Traducción en camino.", "Translation on its way.")),
                    |en| format!(r#"<td lang="en">{}</td>"#, h(en)),
                );
                format!(r#"<tr>{number}<td lang="es">{}</td>{en}</tr>"#, h(&s.es))
            })
            .collect();
        let translation = section("traduccion", l.t("Traducción", "Translation"), &format!(
            r#"<table class="idiomas"><thead><tr>{}<th scope="col" lang="es">Español</th><th scope="col" lang="en">English</th></tr></thead><tbody>{rows}</tbody></table>"#,
            if many { "<td></td>" } else { "" },
        ));

        // Each explanation is one click away, on the page about the language.
        let more = |anchor: &str, text: &str| {
            format!(r##"<p><a class="chip" href="{}#{anchor}">{text} <span aria-hidden="true">→</span></a></p>"##, self.url(l, &format!("{}/{ABOUT}/", d.slug)))
        };
        let spellings = section("ortografias", l.t("Otras ortografías", "Other spellings"), &format!(
            "{}{}",
            self.spellings(l, d, e),
            more("ortografia", &h(d.ui(l, "spelling"))),
        ));
        let dialects = if d.has_dialects() {
            section("dialectos", l.t("Dónde se usa", "Where it is used"), &format!(
                "{}{}",
                self.dialects(l, d, e),
                more("macro-dialectos", l.t("Qué es un macro-dialecto", "What a macro-dialect is")),
            ))
        } else {
            let list: String = d.language["dictionaries"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| words(&m["sources"]).iter().any(|s| e.sources().contains(s)))
                .map(|m| format!(r#"<li class="tag tag--soft">{}</li>"#, h(l.of(m))))
                .collect();
            section("materiales", l.t("Materiales que la registran", "Materials that record it"), &format!(
                r#"<ul class="tag-list">{list}</ul>{}"#,
                more("materiales", l.t("Conoce los materiales", "About the materials")),
            ))
        };

        let mut usage: Vec<String> = Vec::new();
        if let Some(u) = &e.usage {
            usage.push(format!("<p>{}</p>", h(meaning(l, u))));
        }
        for p in &e.pos {
            let note = l.of(&d.category(p)["use"]);
            if !note.is_empty() {
                usage.push(format!(r#"<p class="nota"><strong>{}.</strong> {}</p>"#, h(&capital(l.of(d.category(p)))), h(note)));
            }
        }
        let usage = if usage.is_empty() { String::new() } else { section("uso", l.t("Cómo se usa", "How it is used"), &usage.concat()) };

        let subject = q(&format!("Corpus: {}", e.word));
        let examples = if e.examples.is_empty() {
            format!(
                r#"<p class="pendiente">{} <a href="mailto:{EMAIL}?subject={subject}">{}</a></p>"#,
                l.t("Todavía no tenemos frases con esta palabra.", "We have no phrases with this word yet."),
                l.t("Comparte una", "Share one"),
            )
        } else {
            let list: String = e
                .examples
                .iter()
                .map(|x| {
                    let (first, second) = (l.t(&x.es, &x.en), l.t(&x.en, &x.es));
                    let other = l.t("en", "es");
                    format!(
                        r#"<li><p class="lang" lang="{code}">{}</p><p>{}</p><p class="caption" lang="{other}">{}</p><p class="caption fuente">{}</p></li>"#,
                        h(&x.text),
                        h(first),
                        h(second),
                        cited(d, x)
                    )
                })
                .collect();
            format!(r#"<ul class="frases">{list}</ul>"#)
        };
        // A quoted article brings its own sentences.
        let examples = if e.examples.is_empty() && !e.quotes.is_empty() { String::new() } else { section("frases", l.t("Frases", "Phrases"), &examples) };

        let quotes = if e.quotes.is_empty() {
            String::new()
        } else {
            let list: String = e
                .quotes
                .iter()
                .map(|x| {
                    let source = h(d.sources[&x.source]["short"].as_str().unwrap_or(""));
                    format!(r#"<li><blockquote lang="es">{}</blockquote><p class="caption fuente">{source}</p></li>"#, article(&x.text, code))
                })
                .collect();
            section("cita", l.t("En el diccionario original", "In the original dictionary"), &format!(
                r#"<p class="caption">{}</p><ul class="frases">{list}</ul>"#,
                l.t(
                    "Cita textual, con la ortografía y las frases del original.",
                    "Quoted word for word, in the spelling and the Spanish of the original.",
                ),
            ))
        };

        let conjugations = d.conjugations(e);
        let conjugate = if conjugations.is_empty() {
            String::new()
        } else {
            let links: String = conjugations
                .iter()
                .enumerate()
                .map(|(i, (variant, page, form))| {
                    format!(
                        r#"<a class="pill{}" href="{}?{}={}">{} <span class="pill__nota">{}</span></a>"#,
                        if i == 0 { "" } else { " pill--soft" },
                        self.mati(&format!("{}{page}/", l.t("conjugator/", "conjugator/en/"))),
                        l.t("verbo", "verb"),
                        q(form),
                        h(form),
                        h(d.short(l, variant)),
                    )
                })
                .collect();
            format!(
                r#"<section class="conjuga" aria-labelledby="conjuga"><h2 id="conjuga">{}</h2><p>{}</p><div class="conjuga__botones">{links}</div></section>"#,
                l.t("Conjuga este verbo", "Conjugate this verb"),
                l.t("Mira cómo cambia con cada persona y cada tiempo.", "See how it changes with each person and tense."),
            )
        };

        let see: String = e
            .see
            .iter()
            .filter_map(|id| d.get(id))
            .map(|o| {
                format!(
                    r#"<li><a class="ficha" href="{}"><span class="lang" lang="{code}">{}</span><span>{}</span></a></li>"#,
                    self.url(l, &format!("{}/{}/", d.slug, o.id)),
                    h(&o.word),
                    h(meaning(l, &o.senses[0]))
                )
            })
            .collect();
        let see = if see.is_empty() {
            String::new()
        } else {
            section("parecidas", &h(d.ui(l, "see")), &format!(r#"<ul class="fichas">{see}</ul>"#))
        };

        let mut sources: Vec<&str> = Vec::new();
        for s in e.forms.iter().map(|f| &f.source).chain(e.examples.iter().map(|x| &x.source)) {
            let text = l.of(&d.sources[s]);
            if !sources.contains(&text) {
                sources.push(text);
            }
        }
        let body = format!(
            r#"<div class="wrap wrap--palabra">
<nav class="regreso" aria-label="{crumbs}"><a class="chip chip--soft" href="{back}">← {back_label}</a>{search}</nav>
<article class="palabra">
<header class="palabra__cabeza patron"><h1><span class="lang" lang="{code}">{headword}</span>{number}</h1><ul class="tag-list">{tags}</ul></header>
{translation}{conjugate}
<div class="pares">{spellings}{dialects}</div>
{usage}{examples}{quotes}{see}
<footer class="palabra__pie caption"><p>{sources_label}: {sources}</p><p><a href="mailto:{EMAIL}?subject={subject}">{fix}</a></p></footer>
</article>
</div>"#,
            crumbs = l.t("Volver y buscar", "Back and search"),
            back = self.url(l, &format!("{}/", d.slug)),
            back_label = l.t("Diccionario", "Dictionary"),
            search = self.search_box(l, d, "buscador--corto"),
            headword = h(&e.word),
            sources_label = l.t("Fuentes", "Sources"),
            sources = h(&sources.join(" ")),
            fix = l.t("¿Ves un error? Escríbenos", "Spotted a mistake? Write to us"),
        );
        let meanings = e.senses.iter().take(3).map(|s| meaning(l, s)).collect::<Vec<_>>().join("; ");
        self.render(l, Page {
            title: format!("{} · {} · Corpus", e.word, meaning(l, &e.senses[0])),
            description: format!("{} {}: {meanings}.", e.word, d.ui(l, "in_language")),
            path: format!("{}/{}/", d.slug, e.id),
            body,
            script: false,
            dictionary: Some(d),
        })
    }

    /// The word in each sub-dialect, grouped by macro-dialect. A word shared
    /// by many ([`WIDESPREAD`]) is described by its macro-dialects; the forms
    /// of each sub-dialect stay one click away.
    fn dialects(&self, l: Locale, d: &Dictionary, e: &Entry) -> String {
        let code = d.code();
        let variants = e.variants();
        let mut out = String::new();
        let mut macros = String::new();
        for m in d.language["macrodialects"].as_array().into_iter().flatten() {
            let mut rows = String::new();
            for v in variants.iter().filter(|v| d.variant(v)["macro"] == m["id"]) {
                let forms: Vec<String> = e
                    .forms
                    .iter()
                    .filter(|f| f.v == **v)
                    .map(|f| {
                        let owner = if f.poss { l.t(" (con dueño)", " (with an owner)") } else { "" };
                        format!(r#"<span class="lang" lang="{code}">{}</span>{owner}"#, h(&f.f))
                    })
                    .collect();
                let iso = d.variant(v)["iso"].as_str().map(|c| format!(" ({})", c.to_uppercase())).unwrap_or_default();
                let _ = write!(
                    rows,
                    "<div><dt>{}: <strong>{}{iso}</strong></dt><dd>{}</dd></div>",
                    l.t("Sub-dialecto", "Sub-dialect"),
                    h(l.of(d.variant(v))),
                    forms.join(", ")
                );
            }
            if !rows.is_empty() {
                let _ = write!(macros, r#"<li class="tag tag--soft">{}</li>"#, h(l.of(m)));
                let _ = write!(
                    out,
                    r#"<div class="macro"><h3>{}: <strong>{}</strong></h3><dl class="dialectos">{rows}</dl></div>"#,
                    l.t("Macro-dialecto", "Macro-dialect"),
                    h(l.of(m)),
                );
            }
        }
        if variants.len() < WIDESPREAD {
            return out;
        }
        format!(
            r#"<p>{}</p><ul class="tag-list">{macros}</ul><details><summary>{}</summary>{out}</details>"#,
            l.t("Palabra extendida. Macro-dialectos:", "A widespread word. Macro-dialects:"),
            l.t("Ver la forma de cada sub-dialecto", "See the form in each sub-dialect"),
        )
    }

    /// Non-standard spellings: ACK and INALI; the way each source writes the
    /// word is one click away.
    fn spellings(&self, l: Locale, d: &Dictionary, e: &Entry) -> String {
        let row = |name: &str, words: &[String]| {
            format!("<div><dt>{name}</dt><dd>{}</dd></div>", words.iter().map(|w| h(w)).collect::<Vec<_>>().join(", "))
        };
        let mut main = String::new();
        if let Some(ack) = &e.ack {
            main += &row(r#"<abbr title="Andrews-Campbell-Karttunen">ACK</abbr>"#, std::slice::from_ref(ack));
        }
        if let Some(inali) = &e.inali {
            main += &row(r#"<abbr title="Instituto Nacional de Lenguas Indígenas">INALI</abbr>"#, std::slice::from_ref(inali));
        }
        // Each spelling goes with its dialect, or with its material where there are no dialects.
        let mut by_variant: Vec<(&str, Vec<String>)> = Vec::new();
        for f in &e.forms {
            for s in &f.spelled {
                let whose = if d.has_dialects() { &f.v } else { &f.source };
                match by_variant.iter_mut().find(|(v, _)| v == whose) {
                    Some((_, list)) if list.contains(s) => {}
                    Some((_, list)) => list.push(s.clone()),
                    None => by_variant.push((whose, vec![s.clone()])),
                }
            }
        }
        let others: String = by_variant.iter().map(|(v, list)| row(&format!("ILV, {}", h(d.short(l, v))), list)).collect();
        if main.is_empty() && others.is_empty() {
            return format!(r#"<p class="pendiente">{}</p>"#, l.t("Se escribe igual en todas las fuentes.", "Written the same in every source."));
        }
        if !d.has_dialects() {
            let list: String = by_variant.iter().map(|(s, list)| row(&h(d.sources[s]["short"].as_str().unwrap_or("")), list)).collect();
            return format!(r#"<dl class="dialectos">{list}</dl>"#);
        }
        let mut out = format!(r#"<p class="caption">{}</p>"#, l.t("No estándar: así aparece en otros libros.", "Non-standard: how other books write it."));
        if !main.is_empty() {
            let _ = write!(out, r#"<dl class="dialectos">{main}</dl>"#);
        }
        if !others.is_empty() {
            let _ = write!(
                out,
                r#"<details><summary>{}</summary><dl class="dialectos">{others}</dl></details>"#,
                l.t("Ver cómo la escribe cada fuente", "See how each source writes it"),
            );
        }
        out
    }
}

/// The source of a phrase, with the work it takes it from.
fn cited(d: &Dictionary, x: &Example) -> String {
    let short = h(d.sources[&x.source]["short"].as_str().unwrap_or(""));
    let Some(cite) = &x.cite else { return short };
    // «CY1:94» is page 94 of the work the source calls CY1.
    let (work, page) = cite.split_once(':').unwrap_or((cite, ""));
    match d.sources[&x.source]["cites"][work].as_str() {
        Some(work) if page.is_empty() => format!("{} · {short}", h(work)),
        Some(work) => format!("{}, p. {} · {short}", h(work.trim_end_matches('.')), h(page)),
        None => short,
    }
}

/// A quoted article: Nahuatl in bold and labels in italics, as printed; a paragraph for each subentry.
fn article(text: &str, code: &str) -> String {
    let mut out = String::new();
    for part in text.split(" ¶ ") {
        let (mut bold, mut italic) = (false, false);
        out += "<p>";
        for c in part.chars() {
            match c {
                '*' => {
                    bold = !bold;
                    out += &if bold { format!(r#"<strong lang="{code}">"#) } else { "</strong>".into() };
                }
                '_' => {
                    italic = !italic;
                    out += if italic { "<em>" } else { "</em>" };
                }
                c => out += &h(c.encode_utf8(&mut [0; 4])),
            }
        }
        out += "</p>";
    }
    out
}

/// The meaning in the page's language; Spanish while the English is missing.
fn meaning(l: Locale, t: &Text) -> &str {
    match l {
        Locale::Es => &t.es,
        Locale::En => t.en.as_deref().unwrap_or(&t.es),
    }
}

/// The texts of a JSON list.
fn words(v: &Value) -> Vec<&str> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).collect()
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// 10 719 in Spanish, 10,719 in English.
fn thousands(n: usize, l: Locale) -> String {
    if n < 1000 {
        n.to_string()
    } else {
        format!("{}{}{:03}", n / 1000, l.t("\u{202f}", ","), n % 1000)
    }
}
