//! Checks the Wixárika dictionary, and searches the real data.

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

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(path: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(root().join(path)).unwrap()).unwrap()
}

fn json(name: &str) -> Value {
    read(&format!("corpus/data/wixarika/{name}"))
}

fn entries() -> Vec<Entry> {
    fs::read_dir(root().join("corpus/data/wixarika/entries"))
        .unwrap()
        .map(|f| f.unwrap().path())
        .flat_map(|f| parse(&fs::read_to_string(&f).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", f.display())))
        .collect()
}

fn index() -> Index {
    Index::new(Language::Wixarika, entries().iter().map(|e| Row::new(Language::Wixarika, e)).collect())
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
        assert!(e.forms.iter().all(|f| f.v == "wixarika" && sources.get(&f.source).is_some()), "{}", e.id);
        assert!(e.see.iter().all(|s| ids.contains(s.as_str()) && *s != e.id), "{}: {:?}", e.id, e.see);
        if let Some(other) = seen.insert((&e.word, e.n), &e.id) {
            panic!("{} is in {other} and {}", e.word, e.id);
        }
        assert!(e.word.to_lowercase().chars().all(|c| "aeiɨuáéíú\u{301}hkmnprstwxy' -".contains(c)), "{}", e.word);
        // s is only in ts, but for one word that Mi primer vocabulario prints this way.
        assert!(!e.word.to_lowercase().replace("ts", "").contains('s') || e.word == "xakaste", "{}", e.word);
        assert!(letters.contains(Language::Wixarika.initial(&e.word).as_str()), "{}", e.word);
    }
}

/// Only the two vocabularies under CC BY-NC-SA lend their sentences.
#[test]
fn sentences_come_from_the_open_vocabularies() {
    let all = entries();
    let examples: Vec<_> = all.iter().flat_map(|e| &e.examples).collect();
    assert!(examples.len() > 1000, "{}", examples.len());
    for x in examples {
        assert!(["hch-1954", "hch-1950"].contains(&x.source.as_str()), "{}", x.text);
        assert!(!x.text.is_empty() && !x.es.is_empty() && !x.en.is_empty(), "{}", x.text);
    }
}

#[test]
fn verbs_link_to_the_conjugator() {
    let conjugator = read("coniugatio/data/languages/wixarika.json");
    let mut left: HashSet<&str> = conjugator["conjugation"]["lexicon"].as_array().unwrap().iter().map(|v| v["entry"].as_str().unwrap()).collect();
    let known = left.clone();
    for e in &entries() {
        if let Some(verb) = &e.conj {
            assert!(e.is_verb() && known.contains(verb.as_str()), "{}: {verb}", e.id);
            left.remove(verb.as_str());
        }
    }
    assert!(left.is_empty(), "without a page: {left:?}");
}

#[test]
fn people_find_the_word() {
    let index = index();
    let first = |q: &str| index.search(q, &Filters::default()).first().map(|r| r.w.clone()).unwrap_or_default();
    for (query, word) in [
        ("haa", "haa"), ("ha", "haa"), ("agua", "haa"), ("water", "haa"), ("maxa", "maxa"), ("venado", "maxa"), ("deer", "maxa"),
        ("kwie", "kwie"), ("cuíe", "kwie"), ("tuutú", "tuutú"), ("tuutu", "tuutú"), ("flor", "tuutú"), ("tutu", "tutu"),
        ("'ɨrɨ", "'ɨrɨ"), ("ïrï", "'ɨrɨ"), ("+r+", "'ɨrɨ"), ("flecha", "'ɨrɨ"), ("wixarika", "wixárika"), ("Viixáarica", "wixárika"),
        ("hikuri", "híkuri"), ("peyote", "híkuri"), ("sḯcï", "tsɨkɨ"), ("perro", "tsɨkɨ"), ("dog", "tsɨkɨ"), ("niuqui", "niuki"),
        ("Tatevarí", "Tatewari"), ("coyote", "yaawi"), ("sol", "tau"), ("iku", "'ikú"),
    ] {
        assert_eq!(first(query), word, "searching {query}");
    }
}

#[test]
fn it_filters_by_type_and_material() {
    let index = index();
    let only = |f: Filters| index.search("", &f);
    for (source, least) in [("hch-1954", 1400), ("hch-2007", 1000), ("hch-1981", 900), ("hch-glosario", 300), ("hch-2018", 50), ("hch-1950", 50)] {
        let words = only(Filters { sources: vec![source.into()], ..Default::default() });
        assert!(words.len() > least && words.iter().all(|r| r.s.iter().any(|s| s == source)), "{source}: {}", words.len());
    }
    let verbs = only(Filters { pos: "v".into(), letter: "kw".into(), ..Default::default() });
    assert!(verbs.len() > 5 && verbs.iter().all(|r| r.w.to_lowercase().starts_with("kw")));
    let u = only(Filters { letter: "u".into(), ..Default::default() });
    assert!(u.iter().any(|r| r.w == "'uka"));
}
