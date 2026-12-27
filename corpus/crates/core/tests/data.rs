//! Checks the Nahuatl dictionary and searches the real data. Maya: `maya.rs`.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::PathBuf,
};

use corpus_core::{
    entry::{parse, Entry},
    search::{Filters, Gloss, Index, Row},
    spelling::Language,
};
use serde_json::Value;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/nahuatl")
}

fn json(name: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(folder().join(name)).unwrap()).unwrap()
}

fn entries() -> Vec<Entry> {
    let mut files: Vec<_> = fs::read_dir(folder().join("entries")).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    files
        .iter()
        .flat_map(|f| parse(&fs::read_to_string(f).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", f.display())))
        .collect()
}

#[test]
fn entries_are_complete() {
    let (sources, language) = (json("sources.json"), json("language.json"));
    let list = |key: &str| -> HashSet<String> {
        language[key].as_array().unwrap().iter().map(|v| v["id"].as_str().unwrap().to_string()).collect()
    };
    let (variants, categories) = (list("variants"), list("categories"));
    let macros = list("macrodialects");
    assert!(language["variants"].as_array().unwrap().iter().all(|v| macros.contains(v["macro"].as_str().unwrap())));
    let in_a_dictionary: HashSet<&str> = language["dictionaries"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|d| d["sources"].as_array().unwrap())
        .map(|s| s.as_str().unwrap())
        .collect();
    let all = entries();
    let ids: HashSet<&str> = all.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids.len(), all.len(), "two entries share an id");
    for e in &all {
        assert!(!e.id.is_empty() && e.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{}", e.id);
        assert!(!e.pos.is_empty() && !e.senses.is_empty() && !e.forms.is_empty(), "{} is incomplete", e.id);
        assert!(e.pos.iter().all(|p| categories.contains(p)), "{}: {:?}", e.id, e.pos);
        assert!(e.senses.iter().all(|s| !s.es.is_empty() && s.en.as_deref().is_some_and(|en| !en.is_empty())), "{}", e.id);
        // Our own words, from the conjugator and the classes, are not a dictionary to choose.
        assert!(e.sources().iter().all(|s| in_a_dictionary.contains(s) || ["conjugador", "clase"].contains(s)), "{}: not in any dictionary of the filter", e.id);
        assert!(e.see.iter().all(|s| ids.contains(s.as_str()) && *s != e.id), "{}: {:?}", e.id, e.see);
        assert!(e.quotes.iter().all(|q| sources.get(&q.source).is_some()), "{}: quote without a source", e.id);
        for (variant, source) in e.forms.iter().map(|f| (Some(&f.v), &f.source)).chain(e.examples.iter().map(|x| (None, &x.source))) {
            assert!(variant.map_or(true, |v| variants.contains(v)), "{}: {variant:?}", e.id);
            assert!(sources.get(source).is_some(), "{}: unknown source {source}", e.id);
        }
        assert!(!e.word.contains(' '), "{} is a phrase, not a word", e.word);
        // Tlâjkuilolpamitl: no c, q, z, w or h except in ch and foreign names.
        let plain = e.word.replace("ch", "");
        assert!(!plain.contains(['c', 'q', 'z', 'w']), "{}: {}", e.id, e.word);
    }
}

/// The same word is never entered twice: homographs are numbered on purpose.
#[test]
fn no_word_is_repeated() {
    let mut seen: HashMap<(String, Option<u32>), String> = HashMap::new();
    for e in entries() {
        if let Some(other) = seen.insert((e.word.clone(), e.n), e.id.clone()) {
            panic!("{} is in {other} and {}", e.word, e.id);
        }
    }
}

/// A doubled vowel is written once, or with the circumflex where two pieces meet (tla + ana → tlâna).
#[test]
fn no_vowel_is_written_twice() {
    let doubled = |w: &str| {
        let w: Vec<char> = corpus_core::spelling::fold(w).chars().collect();
        w.windows(2).any(|p| p[0] == p[1] && "aeiou".contains(p[0]))
    };
    for e in entries() {
        assert!(!doubled(&e.word), "{}", e.word);
        e.forms.iter().for_each(|f| assert!(!doubled(&f.f), "{} in {}", f.f, e.word));
        e.examples.iter().for_each(|x| assert!(!doubled(&x.text), "{} in {}", x.text, e.word));
    }
}

/// Only transitive verbs are cited with tla- (instead of ki- or k-).
#[test]
fn verbs_are_cited_without_ki() {
    for e in entries().iter().filter(|e| e.has_pos("vt") && !e.has_pos("vi") && !e.word.contains(' ')) {
        let object = e.forms.iter().flat_map(|f| &f.spelled).all(|s| s.starts_with("ki") && !s.starts_with("kiaw") && !s.starts_with("kiew"));
        if object && e.forms.iter().any(|f| !f.spelled.is_empty()) {
            assert!(!e.word.starts_with('k'), "{}", e.word);
        }
    }
    // Any other verb in ki- has it in its root: kisa, kikistinemi, kikinaka…
    for e in entries().iter().filter(|e| e.is_verb() && e.word.starts_with("ki")) {
        assert!(["kis", "kikis", "kiaui", "kikinaka", "kimich", "kikilpi", "kikitsika", "kikisi", "kikisoa", "kiyo",
            // Michoacán: verbs said with someone in mind («hide from someone»), and kikixkia «itch».
            "kikixkia", "kixkia", "kimołatilia", "kimomaxtilia", "kimoseuilia", "kimontulia"].iter().any(|root| e.word.starts_with(root)), "{}", e.word);
    }
}

#[test]
fn people_find_the_word() {
    let rows: Vec<Row> = entries().iter().map(|e| Row::new(Language::Nahuatl, e)).collect();
    let index = Index::new(Language::Nahuatl, rows);
    let first = |q: &str| index.search(q, &Filters::default()).first().map(|r| r.w.clone()).unwrap_or_default();
    for (query, word) in [
        ("kalli", "kalli"), ("calli", "kalli"), ("Kajli", "kalli"), ("kali", "kalli"), ("casa", "kalli"), ("house", "kalli"),
        ("kikua", "tlakua"), ("kikwa", "tlakua"), ("comer", "tlakua"), ("nikua", "tlakua"), ("kinemilia", "tlanemilia"),
        ("cuahuitl", "kuauitl"), ("kojtli", "kuauitl"), ("árbol", "kuauitl"), ("arbol", "kuauitl"), ("tree", "kuauitl"),
        ("tlahcuiloa", "tlâjkuiloa"), ("escribir", "tlâjkuiloa"), ("agua", "atl"), ("dormir", "kochi"), ("sleep", "kochi"),
        ("cihuatl", "siuatl"), ("mujer", "siuatl"), ("correr", "motlaloa"), ("nokal", "kalli"), ("mordido por la luna", "tlakua"), ("ueyi ojtli", "ojtli"), ("łakua", "tlakua"), ("siuał", "siuatl"),
    ] {
        assert_eq!(first(query), word, "searching {query}");
    }
}

/// The Mecayapan dictionary may be copied only unaltered: every quotation is an article, word for word.
#[test]
fn quotations_are_unaltered() {
    let articles = fs::read_to_string(folder().join("../../tools/nhx_articulos.txt")).unwrap();
    let articles: HashSet<&str> = articles.lines().collect();
    let all = entries();
    assert!(all.iter().filter(|e| !e.quotes.is_empty()).count() > 2000);
    for q in all.iter().flat_map(|e| &e.quotes) {
        assert!(articles.contains(q.text.as_str()), "{}", q.text);
        assert!(q.text.matches('*').count() % 2 == 0 && q.text.matches('_').count() % 2 == 0, "{}", q.text);
    }
}

/// Mecayapan has t where others have tl: tâjtoua is in tlâjtoa.
#[test]
fn mecayapan_words_join_their_partners() {
    let all = entries();
    for (form, word) in [("tâjtoua", "tlâjtoa"), ("takua", "tlakua"), ("kouaj", "kouatl"), ("metaj", "metlatl"), ("ojti", "ojtli"), ("sitalin", "sitlalin")] {
        let e = all.iter().find(|e| e.word == word).unwrap();
        assert!(e.forms.iter().any(|f| f.v == "mecayapan" && f.source == "nhx" && f.f == form), "{form} is not in {word}");
    }
}

/// Michoacán has ł where others have tl: łakua is in tlakua. It is never printed as a plain l.
#[test]
fn michoacan_words_join_their_partners() {
    let all = entries();
    for (form, word) in [("łakua", "tlakua"), ("siuał", "siuatl"), ("ał", "atl"), ("łâjtua", "tlâjtoa"), ("mekał", "mekatl")] {
        let e = all.iter().find(|e| e.word == word).unwrap();
        assert!(e.forms.iter().any(|f| f.v == "michoacan" && f.source == "ncl" && f.f == form), "{form} is not in {word}");
    }
    let sentences: HashSet<&str> = all.iter().flat_map(|e| &e.examples).filter(|x| x.source == "ncl").map(|x| x.text.as_str()).collect();
    assert!(sentences.len() > 1600, "{}", sentences.len());
    assert!(all.iter().flat_map(|e| &e.examples).all(|x| !x.es.is_empty() && !x.en.is_empty()));
}

/// Hueyapan ends in -e where others end in -i: ojtle is in ojtli, with his spelling beside ours.
#[test]
fn hueyapan_words_join_their_partners() {
    let all = entries();
    for (spelled, word) in [("ojtle", "ojtli"), ("tlaxkalle", "tlaxkalli"), ("soatl", "siuatl"), ("güexolotl", "uexolotl")] {
        let e = all.iter().find(|e| e.word == word).unwrap();
        assert!(e.forms.iter().any(|f| f.v == "hueyapan" && f.source == "nhm" && f.spelled.iter().any(|s| s == spelled)), "{spelled} is not in {word}");
    }
    assert!(all.iter().filter(|e| e.forms.iter().any(|f| f.source == "nhm")).all(|e| e.senses.iter().all(|s| s.en.is_some())));
    // The sentences of his lessons go under their words.
    let tepetl = all.iter().find(|e| e.word == "tepetl").unwrap();
    assert!(tepetl.examples.iter().any(|x| x.source == "nhm" && x.text == "Nopali tekiti pan tepetl."));
    let sentences: std::collections::HashSet<&str> =
        all.iter().flat_map(|e| &e.examples).filter(|x| x.source == "nhm").map(|x| x.text.as_str()).collect();
    assert!(sentences.len() > 150, "{}", sentences.len());
}

#[test]
fn filters_narrow_the_list() {
    let index = Index::new(Language::Nahuatl, entries().iter().map(|e| Row::new(Language::Nahuatl, e)).collect());
    let only = |f: Filters| index.search("", &f);
    let verbs = only(Filters { pos: "v".into(), letter: "tl".into(), ..Default::default() });
    assert!(verbs.len() > 100 && verbs.iter().all(|r| r.w.starts_with("tl") || r.w.starts_with('ł')));
    let ours = only(Filters { sources: vec!["conjugador".into(), "clase".into()], ..Default::default() });
    assert!(ours.len() > 50 && ours.len() < 1000, "{}", ours.len());
    let phrases = only(Filters { phrases: true, ..Default::default() });
    assert!(!phrases.is_empty() && phrases.iter().all(|r| !r.x.is_empty()));
    assert!(only(Filters { variants: vec!["tlamacazapa".into()], ..Default::default() }).len() > 1000);
}

#[test]
fn the_list_can_start_from_spanish() {
    let index = Index::new(Language::Nahuatl, entries().iter().map(|e| Row::new(Language::Nahuatl, e)).collect());
    let casa = &index.meanings(Gloss::Es, "casa", &Filters::default())[0];
    assert_eq!((casa.g, casa.words[0].w.as_str()), ("casa", "kalli"));
    let c = index.meanings(Gloss::Es, "", &Filters { letter: "c".into(), ..Default::default() });
    assert!(c.len() > 100 && c.iter().all(|m| m.g.trim_start_matches(['¿', '¡']).to_lowercase().starts_with(['c', 'ç'])));
    // A verb filter leaves only verbs under each meaning.
    let verbs = index.meanings(Gloss::Es, "", &Filters { pos: "v".into(), ..Default::default() });
    assert!(verbs.iter().all(|m| m.words.iter().all(|w| w.p.iter().any(|p| p.starts_with('v')))));
}
