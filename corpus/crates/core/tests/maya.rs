//! Checks the Yucatec Maya dictionary, and searches the real data.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::PathBuf,
};

use corpus_core::{
    entry::{parse, Entry},
    search::{Filters, Index, Row},
    spelling::Language,
};
use serde_json::Value;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/maya")
}

fn json(name: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(folder().join(name)).unwrap()).unwrap()
}

fn entries() -> Vec<Entry> {
    fs::read_dir(folder().join("entries"))
        .unwrap()
        .map(|f| f.unwrap().path())
        .flat_map(|f| parse(&fs::read_to_string(&f).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", f.display())))
        .collect()
}

fn index() -> Index {
    Index::new(Language::Maya, entries().iter().map(|e| Row::new(Language::Maya, e)).collect())
}

#[test]
fn entries_are_complete() {
    let (sources, language, all) = (json("sources.json"), json("language.json"), entries());
    let categories: HashSet<&str> = language["categories"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
    let letters: HashSet<&str> = language["letters"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
    let ids: HashSet<&str> = all.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids.len(), all.len(), "two entries share an id");
    let mut seen: HashMap<(&str, Option<u32>), &str> = HashMap::new();
    for e in &all {
        assert!(!e.id.is_empty() && e.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{}", e.id);
        assert!(!e.pos.is_empty() && !e.senses.is_empty() && !e.forms.is_empty(), "{} is incomplete", e.id);
        assert!(e.pos.iter().all(|p| categories.contains(p.as_str())), "{}: {:?}", e.id, e.pos);
        assert!(e.senses.iter().all(|s| !s.es.is_empty() && s.en.as_deref().is_some_and(|en| !en.is_empty())), "{}", e.id);
        assert!(e.forms.iter().all(|f| f.v == "yucateco" && sources.get(&f.source).is_some()), "{}", e.id);
        assert!(e.see.iter().all(|s| ids.contains(s.as_str()) && *s != e.id), "{}: {:?}", e.id, e.see);
        if let Some(other) = seen.insert((&e.word, e.n), &e.id) {
            panic!("{} is in {other} and {}", e.word, e.id);
        }
        // The 1984 alphabet, but for two greetings that came from Spanish.
        let plain = e.word.replace("ch", "");
        assert!(!plain.contains(['c', 'h', 'q', 'v', 'z', 'ñ', 'f', 'g']), "{}", e.word);
        assert!(letters.contains(Language::Maya.initial(&e.word).as_str()) || ["d", "r"].contains(&Language::Maya.initial(&e.word).as_str()), "{}", e.word);
    }
}

/// Only the 2025 dictionary, an open educational resource, lends its sentences;
/// those it takes from the INEA dictionary (MB) are left out.
#[test]
fn sentences_come_from_the_open_dictionary() {
    let (all, sources) = (entries(), json("sources.json"));
    let examples: Vec<_> = all.iter().flat_map(|e| &e.examples).collect();
    assert!(examples.len() > 3000, "{}", examples.len());
    for x in examples {
        assert_eq!(x.source, "yua-2025", "{}", x.text);
        assert!(!x.text.is_empty() && !x.es.is_empty() && !x.en.is_empty(), "{}", x.text);
        assert!(!x.cite.as_deref().unwrap_or("").starts_with("MB"), "{}", x.text);
    }
    assert!(sources["yua-2025"]["cites"]["MB"].is_null());
}

#[test]
fn people_find_the_word() {
    let index = index();
    let first = |q: &str| index.search(q, &Filters::default()).first().map(|r| r.w.clone()).unwrap_or_default();
    for (query, word) in [
        ("k'iin", "k'iin"), ("K’iin", "k'iin"), ("ts'íib", "ts'íib"), ("dzib", "ts'íib"), ("tz'ib", "ts'íib"),
        ("naaj", "naj"), ("nah", "naj"), ("otoch", "otoch"), ("in wotoch", "otoch"), ("yotoch", "otoch"),
        ("ja'", "ja'"), ("ha'", "ja'"), ("agua", "ja'"), ("water", "ja'"), ("jaguar", "báalam"), ("balam", "báalam"),
        ("janal", "janal"), ("che'", "che'"), ("ka'an", "ka'an"), ("k'áan", "k'áan"), ("perro", "peek'"), ("dog", "peek'"),
        ("dormir", "wenel"), ("mariposa", "péepen"), ("uinic", "wíinik"), ("ko'olel", "ko'olel"), ("colel", "ko'olel"),
    ] {
        assert_eq!(first(query), word, "searching {query}");
    }
}

#[test]
fn it_filters_by_type_and_material() {
    let index = index();
    let only = |f: Filters| index.search("", &f);
    for source in ["yua-2025", "yua-1998", "yua-2009"] {
        let words = only(Filters { sources: vec![source.into()], ..Default::default() });
        assert!(words.len() > 1000 && words.iter().all(|r| r.s.iter().any(|s| s == source)), "{source}: {}", words.len());
    }
    let positional = only(Filters { pos: "vp".into(), ..Default::default() });
    assert!(positional.len() > 100 && positional.iter().any(|r| r.w == "kultal"));
    let verbs = only(Filters { pos: "v".into(), letter: "k'".into(), ..Default::default() });
    assert!(verbs.len() > 50 && verbs.iter().all(|r| r.w.starts_with("k'")));
}
