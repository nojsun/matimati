//! The search: one box for the language in any spelling, Spanish and English.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    entry::Entry,
    spelling::{fold, Language},
};

/// What the results list needs of an entry; `index.json` is a list of these.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Row {
    pub id: String,
    pub w: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    pub p: Vec<String>,
    pub v: Vec<String>,
    /// The sources that have the word.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub s: Vec<String>,
    /// Other forms: dialects and the spellings of the sources.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub f: Vec<String>,
    pub es: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub en: Vec<String>,
    /// Its phrases: the language, Spanish, English.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub x: Vec<[String; 3]>,
}

impl Row {
    pub fn new(language: Language, e: &Entry) -> Row {
        let key = |w: &str| language.key(w);
        let mut f: Vec<String> = Vec::new();
        for form in &e.forms {
            for s in std::iter::once(&form.f).chain(&form.spelled) {
                // Spellings with the same key as one already there add nothing.
                if key(s) != key(&e.word) && !f.iter().any(|g| key(g) == key(s)) {
                    f.push(s.clone());
                }
            }
        }
        Row {
            id: e.id.clone(),
            w: e.word.clone(),
            n: e.n,
            p: e.pos.clone(),
            v: e.variants().into_iter().map(String::from).collect(),
            s: e.sources().into_iter().map(String::from).collect(),
            f,
            es: e.senses.iter().map(|s| s.es.clone()).collect(),
            en: e.senses.iter().filter_map(|s| s.en.clone()).collect(),
            x: e.examples.iter().map(|x| [x.text.clone(), x.es.clone(), x.en.clone()]).collect(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Filters {
    pub letter: String,
    /// A category: "s", "adj"… or "v" for every verb.
    pub pos: String,
    /// Sub-dialects: one, or all those of a macro-dialect. Empty: any.
    pub variants: Vec<String>,
    /// The sources of a dictionary. Empty: any.
    pub sources: Vec<String>,
    pub phrases: bool,
}

impl Filters {
    /// Every filter but the letter, which depends on the language of the list.
    fn accept(&self, r: &Row) -> bool {
        (self.pos.is_empty() || r.p.iter().any(|p| *p == self.pos || (self.pos == "v" && p.starts_with('v'))))
            && (self.variants.is_empty() || r.v.iter().any(|v| self.variants.contains(v)))
            && (self.sources.is_empty() || r.s.iter().any(|s| self.sources.contains(s)))
            && (!self.phrases || !r.x.is_empty())
    }
}

#[derive(Debug, Serialize)]
pub struct Page<T> {
    pub total: usize,
    pub items: Vec<T>,
}

/// A Spanish or English word with the words that mean it.
#[derive(Debug, Serialize)]
pub struct Meaning<'a> {
    pub g: &'a str,
    pub words: Vec<&'a Row>,
}

/// The language whose words the list shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gloss {
    Es,
    En,
}

struct Keyed {
    row: Row,
    /// The word in lower case, as written.
    written: String,
    /// For the alphabetical order.
    order: String,
    initial: String,
    letters: String,
    key: String,
    /// The key without tla-/mo- and the absolutive, to find nikneki, nokal…
    stem: String,
    forms: Vec<String>,
    /// Each piece of the meanings («casa, hogar» has two), folded.
    es: Vec<String>,
    en: Vec<String>,
    /// Each phrase and its translations, folded, between spaces.
    phrases: Vec<String>,
}

/// One meaning, as a headword: its text, folded, and the rows that have it.
struct Heading {
    text: String,
    folded: String,
    rows: Vec<usize>,
}

pub struct Index {
    language: Language,
    rows: Vec<Keyed>,
    es: Vec<Heading>,
    en: Vec<Heading>,
}

/// The meanings of every word turned around, in alphabetical order.
fn headings(rows: &[Keyed], senses: fn(&Row) -> &[String]) -> Vec<Heading> {
    let mut by_text: BTreeMap<String, Heading> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        for sense in senses(&r.row) {
            // «secar (para alguien)» is listed under «secar».
            let (mut depth, mut plain) = (0, String::new());
            for c in sense.chars() {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    c if depth <= 0 => plain.push(c),
                    _ => {}
                }
            }
            for piece in plain.split([',', ';']) {
                let text = piece.split_whitespace().collect::<Vec<_>>().join(" ");
                let folded = fold(&text).trim_matches(|c: char| !c.is_alphanumeric()).to_string();
                if folded.is_empty() {
                    continue;
                }
                let h = by_text.entry(folded.clone()).or_insert_with(|| Heading { text, folded, rows: Vec::new() });
                if h.rows.last() != Some(&i) {
                    h.rows.push(i);
                }
            }
        }
    }
    by_text.into_values().collect()
}

fn glosses(senses: &[String]) -> Vec<String> {
    senses
        .iter()
        .flat_map(|s| s.split([',', ';', '(', ')']))
        .map(|p| fold(p).trim().to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

fn stem(language: Language, word: &str, pos: &[String]) -> String {
    let (letters, key) = (language.letters(word), language.key(word));
    if language != Language::Nahuatl {
        return key;
    }
    let verb = pos.iter().any(|p| matches!(p.as_str(), "vi" | "vt" | "vr"));
    if verb {
        let cut = if pos.iter().any(|p| p == "vt") { "tla" } else { "mo" };
        return key.strip_prefix(cut).filter(|s| s.chars().count() > 1).map_or(key.clone(), String::from);
    }
    ["tli", "tl", "li", "in"]
        .iter()
        .find_map(|end| letters.strip_suffix(end))
        .filter(|s| s.chars().count() > 1)
        .map_or(key, |s| language.key(s))
}

/// nikneki, tikneki, kineki… → neki; nokal, mokal, ikal → kal.
fn without_prefix(q: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for p in ["nimits", "nikin", "tikin", "nik", "tik", "nech", "mits", "kin", "ki", "ni", "ti", "k"] {
        if let Some(rest) = q.strip_prefix(p) {
            if rest.chars().count() > 1 {
                out.push((rest.to_string(), true));
            }
            // k + kua is written once: nikua, tikua.
            if p.ends_with('k') && rest.starts_with('u') {
                out.push((format!("k{rest}"), true));
            }
        }
    }
    for p in ["no", "mo", "to", "i", "in", "inin", "amo"] {
        if let Some(rest) = q.strip_prefix(p) {
            if rest.chars().count() > 1 {
                out.push((rest.to_string(), false));
            }
        }
    }
    out
}

/// in wotoch, u yotoch, yich → otoch, ich: Maya puts w or y between the
/// owner, or who does it, and a vowel.
fn without_owner(text: &str) -> Vec<String> {
    let folded = fold(text);
    let words: Vec<&str> = folded.split_whitespace().collect();
    let (owner, rest) = match words.split_first() {
        Some((first, rest)) if !rest.is_empty() && ["in", "a", "u", "k"].contains(first) => (true, rest.join(" ")),
        _ => (false, words.join(" ")),
    };
    let linked = rest.strip_prefix(['w', 'y']).filter(|r| r.chars().count() > 2 && r.starts_with(['a', 'e', 'i', 'o', 'u']));
    let mut out: Vec<String> = linked.map(String::from).into_iter().collect();
    if owner {
        out.push(rest);
    }
    out
}

/// The words of a text, folded, with a space around each one.
fn spaced(text: &str) -> String {
    let folded = fold(text);
    let words: Vec<&str> = folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    format!(" {} ", words.join(" "))
}

/// As written, in lower case, with straight apostrophes.
fn written(text: &str) -> String {
    text.trim().to_lowercase().replace(['’', '‘', 'ʼ'], "'")
}

struct Query {
    written: String,
    folded: String,
    spaced: String,
    letters: String,
    key: String,
    /// kinemilia, kikua → tlanemilia, tlakua.
    cited: Vec<String>,
    stems: Vec<(String, bool)>,
}

impl Query {
    fn new(language: Language, text: &str) -> Query {
        let k = language.key(text);
        let folded = fold(text).split_whitespace().collect::<Vec<_>>().join(" ");
        let (written, letters, spaced) = (written(text), language.letters(text), spaced(text));
        if language == Language::Maya {
            let stems = without_owner(text).iter().flat_map(|w| [true, false].map(|verb| (language.key(w), verb))).collect();
            return Query { written, folded, spaced, letters, key: k, cited: Vec::new(), stems };
        }
        if language == Language::Wixarika {
            return Query { written, folded, spaced, letters, key: k, cited: Vec::new(), stems: Vec::new() };
        }
        let mut cited = Vec::new();
        for p in ["ki", "k"] {
            if let Some(rest) = k.strip_prefix(p).filter(|r| r.chars().count() > 1) {
                cited.push(format!("tla{rest}"));
            }
        }
        if k.starts_with("ku") {
            cited.push(format!("tla{k}"));
        }
        Query { written, folded, spaced, letters, stems: without_prefix(&k), key: k, cited }
    }
}

/// How well a meaning answers the query; lower is better.
fn gloss_score(glosses: &[String], q: &str) -> Option<u32> {
    let mut best: Option<u32> = None;
    for (i, g) in glosses.iter().enumerate() {
        let later = (i as u32).min(6);
        let score = if g == q {
            10 + later
        } else if g.strip_prefix(q).is_some_and(|r| r.starts_with(' ')) {
            // The person looked for «correr», the meaning is «correr rápido».
            34 + later
        } else if g.split(|c: char| !c.is_alphanumeric()).any(|w| w == q) || (q.contains(' ') && g.contains(q)) {
            40 + later
        } else if q.chars().count() > 2 && g.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(q)) {
            56 + later
        } else {
            continue;
        };
        best = Some(best.map_or(score, |b| b.min(score)));
    }
    best
}

fn score(r: &Keyed, q: &Query) -> Option<u32> {
    let mut best: Option<u32> = None;
    let mut found = |s: u32| best = Some(best.map_or(s, |b| b.min(s)));
    if !q.key.is_empty() {
        let long = q.key.chars().count() > 1;
        if r.written == q.written {
            found(0);
        } else if r.letters == q.letters {
            found(1);
        } else if r.key == q.key {
            found(2);
        } else if r.forms.contains(&q.key) {
            found(4);
        } else if q.cited.contains(&r.key) {
            found(6);
        } else if r.key.starts_with(&q.key) {
            found(26);
        } else if long && r.forms.iter().any(|f| f.starts_with(&q.key)) {
            found(32);
        } else if q.cited.iter().any(|c| c.chars().count() > 5 && r.key.starts_with(c.as_str())) {
            found(36);
        } else if q.key.chars().count() > 2 && r.key.contains(&q.key) {
            found(52);
        }
        let verb = r.row.p.iter().any(|p| matches!(p.as_str(), "vi" | "vt" | "vr"));
        if q.stems.iter().any(|(s, for_verb)| *for_verb == verb && *s == r.stem) {
            found(8);
        }
    }
    if !q.folded.is_empty() {
        gloss_score(&r.es, &q.folded).into_iter().for_each(&mut found);
        gloss_score(&r.en, &q.folded).into_iter().for_each(&mut found);
        if q.folded.chars().count() > 2 && r.phrases.iter().any(|p| p.contains(&q.spaced)) {
            found(48);
        }
    }
    best
}

impl Index {
    pub fn new(language: Language, rows: Vec<Row>) -> Index {
        let rows = rows
            .into_iter()
            .map(|row| {
                Keyed {
                    written: written(&row.w),
                    order: language.order(&row.w),
                    initial: language.initial(&row.w),
                    letters: language.letters(&row.w),
                    stem: stem(language, &row.w, &row.p),
                    key: language.key(&row.w),
                    forms: row.f.iter().map(|f| language.key(f)).collect(),
                    es: glosses(&row.es),
                    en: glosses(&row.en),
                    phrases: row.x.iter().flatten().map(|t| spaced(t)).collect(),
                    row,
                }
            })
            .collect::<Vec<_>>();
        let (es, en) = (headings(&rows, |r| &r.es), headings(&rows, |r| &r.en));
        Index { language, rows, es, en }
    }

    pub fn from_json(language: Language, json: &str) -> Result<Index, serde_json::Error> {
        serde_json::from_str(json).map(|rows| Index::new(language, rows))
    }

    /// The matching words, best first; with no query, in alphabetical order.
    pub fn search(&self, query: &str, filters: &Filters) -> Vec<&Row> {
        let q = Query::new(self.language, query);
        let all = q.folded.is_empty();
        let mut hits: Vec<(u32, &Keyed)> = self
            .rows
            .iter()
            .filter(|r| filters.accept(&r.row) && (filters.letter.is_empty() || r.initial == filters.letter))
            .filter_map(|r| if all { Some((0, r)) } else { score(r, &q).map(|s| (s, r)) })
            .collect();
        hits.sort_by(|(a, x), (b, y)| {
            let common = |r: &Keyed| (r.row.x.is_empty(), std::cmp::Reverse((r.row.v.len(), r.row.s.len())));
            let by_word = || (&x.order, &x.written, x.row.n).cmp(&(&y.order, &y.written, y.row.n));
            if all {
                by_word()
            } else {
                a.cmp(b)
                    .then_with(|| common(x).cmp(&common(y)))
                    .then_with(|| x.letters.len().cmp(&y.letters.len()))
                    .then_with(by_word)
            }
        });
        hits.into_iter().map(|(_, r)| &r.row).collect()
    }

    /// The same list turned around: Spanish or English words, each with the
    /// words that mean it.
    pub fn meanings(&self, gloss: Gloss, query: &str, filters: &Filters) -> Vec<Meaning<'_>> {
        let q = fold(query).split_whitespace().collect::<Vec<_>>().join(" ");
        let list = if gloss == Gloss::Es { &self.es } else { &self.en };
        let mut hits: Vec<(u32, usize, Meaning)> = list
            .iter()
            .filter(|h| h.folded.starts_with(&filters.letter))
            .filter_map(|h| {
                let score = if q.is_empty() { 0 } else { gloss_score(std::slice::from_ref(&h.folded), &q)? };
                let mut words: Vec<&Keyed> =
                    h.rows.iter().map(|i| &self.rows[*i]).filter(|r| filters.accept(&r.row)).collect();
                words.sort_by_key(|r| (r.row.x.is_empty(), std::cmp::Reverse((r.row.v.len(), r.row.s.len())), r.letters.len()));
                let length = if q.is_empty() { 0 } else { h.folded.len() };
                (!words.is_empty())
                    .then(|| (score, length, Meaning { g: &h.text, words: words.into_iter().map(|r| &r.row).collect() }))
            })
            .collect();
        // Stable: ties stay in alphabetical order.
        hits.sort_by_key(|(score, length, _)| (*score, *length));
        hits.into_iter().map(|(_, _, m)| m).collect()
    }
}

/// One page of a list of results.
pub fn page<T>(hits: Vec<T>, offset: usize, limit: usize) -> Page<T> {
    Page { total: hits.len(), items: hits.into_iter().skip(offset).take(limit).collect() }
}
