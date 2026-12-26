//! Conjugation for the Nahuatl of the lower Montaña of Guerrero, as written
//! in *Nijpoua iuan nitlajkuiloua nauatl. Leo y escribo en náhuatl (variante
//! montaña baja)* (SEG, UNICEF and UAQ, 2024), in the SEP spelling
//! (Tlajkuilolpamitl).
//!
//! ```text
//! past  subject  object  verb   tense / plural
//!  o     ni       k      ita    k               onikitak  «lo vi»
//!        ti       —      tlalo  s               (no)tlalos «correrá»
//! ```
//!
//! It is close to Central Nahuatl, with three differences the booklet shows
//! on every page: no circumflex, -oua and -oa for the same ending
//! (notlaloua, kijtoa), and no- as the reflexive of the 3rd person beside
//! nimo-, timo-, tito- (onimotlalo «corrí», onotlaloj «corrió»). The past
//! has four classes, as in the centre: okitak, okis, onotlaloj, otlakuaj.

use serde::{Deserialize, Serialize};

use crate::circumflex::{absorb_weak, join, join_equal};
use crate::conjugate::{Error, Options, Person, Result as Conjugated, Row, Table};
use crate::spanish;

/// The object (or reflexive) prefix a verb takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Object {
    /// Intransitive: nikochi.
    #[default]
    None,
    /// 3rd person «lo»: nikpiya (k- after a vowel or before one: kita).
    Ki,
    /// The indefinite tla- «algo»: tlakua.
    Tla,
    /// Reflexive: nimo-, timo-, no-; tito-, anmo-, no-.
    Mo,
}

impl Object {
    fn from_kind(kind: &str) -> Option<Object> {
        Some(match kind {
            "none" => Object::None,
            "ki" => Object::Ki,
            "tla" => Object::Tla,
            "mo" | "no" => Object::Mo,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    /// nikpiya, tikpiyaj
    Present,
    /// nikpiyaya, tikpiyayaj
    Imperfect,
    /// onikitak, otikitakej
    Preterite,
    /// nikitas, tikitaskej
    Future,
    /// nikpiyaskiya, tikpiyaskiyaj
    Conditional,
    /// xikita, xikitakan; ma nikita
    Optative,
    /// maka tikitas «no lo veas»: maka + future, for tú and ustedes.
    Prohibitive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tense {
    pub id: String,
    pub group: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub form: Form,
    /// amo + form.
    #[serde(default)]
    pub negative: bool,
    #[serde(default)]
    pub es: Option<spanish::Es>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    /// Citation form, the 3rd person singular of the present with its
    /// object: "tlapiya", "tlachiua", "notlaloua".
    pub entry: String,
    /// The verb without prefixes: "piya", "chiua", "tlaloua".
    pub root: String,
    #[serde(default)]
    pub object: Object,
    /// Past class 1–4; inferred from the shape of the root when missing.
    #[serde(default)]
    pub class: Option<u8>,
    /// The verb starts with an i that ki- or tla- absorbs: ki + ijtoa →
    /// kijtoa.
    #[serde(default)]
    pub weak: bool,
    pub meaning: String,
    #[serde(default)]
    pub es: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conjugation {
    pub persons: Vec<Person>,
    pub tenses: Vec<Tense>,
    #[serde(default)]
    pub lexicon: Vec<Entry>,
}

fn is_vowel(c: char) -> bool {
    "aeio".contains(c)
}

/// Writes a verb typed with accents, circumflexes or the older letters
/// (c, qu, hu, tz, z, w) in the SEP spelling.
pub fn to_sep(text: &str) -> String {
    let mut s = String::new();
    for c in text.trim().to_lowercase().chars() {
        let c = match c {
            'â' | 'á' | 'à' | 'ä' | 'ā' => 'a',
            'ê' | 'é' | 'è' | 'ë' | 'ē' => 'e',
            'î' | 'í' | 'ì' | 'ï' | 'ī' => 'i',
            'ô' | 'ó' | 'ò' | 'ö' | 'ō' => 'o',
            'û' | 'ú' | 'ù' | 'ü' => 'u',
            'ç' | 'z' => 's',
            '\'' | '’' | 'ʼ' | 'ꞌ' => 'j',
            '\u{0300}'..='\u{036F}' => continue,
            c => c,
        };
        s.push(c);
    }
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let (piece, step) = match (c, next) {
            ('c', Some('h')) => ("ch", 2),
            ('q', Some('u')) => ("k", 2),
            ('h', Some('u')) | ('u', Some('h')) => ("u", 2),
            // The h of the older spelling is the saltillo: tlahtoa → tlajtoa.
            ('h', _) => ("j", 1),
            ('t', Some('s')) => ("ts", 2),
            ('c', _) => ("k", 1),
            ('w', _) => ("u", 1),
            _ => {
                out.push(c);
                i += 1;
                continue;
            }
        };
        out.push_str(piece);
        i += step;
    }
    out
}

/// Consonants before the last vowel, counting ch, tl, ts as one.
fn consonants_before_last_vowel(stem: &str) -> usize {
    let s: Vec<char> = stem.chars().collect();
    let Some(last) = s.iter().rposition(|&c| is_vowel(c)) else {
        return 0;
    };
    let mut i = last;
    let mut n = 0;
    while i > 0 && !is_vowel(s[i - 1]) {
        let digraph = i >= 2 && matches!((s[i - 2], s[i - 1]), ('c', 'h') | ('t', 'l') | ('t', 's'));
        i -= if digraph { 2 } else { 1 };
        n += 1;
    }
    n
}

fn vowel_count(stem: &str) -> usize {
    stem.chars().filter(|&c| is_vowel(c)).count()
}

/// Past class from the shape of the root: -ia, -oa and -oua (after two
/// syllables: tlaloua, not poua) → 3; two consonants before the last
/// vowel, or one syllable → 1; otherwise 2. Class 4 (kua) and the class-1
/// verbs like ita and maka come from the lexicon.
fn infer_class(root: &str) -> u8 {
    let oua = root.strip_suffix("ua").is_some_and(|s| s.ends_with('o') && vowel_count(s) >= 2);
    if root.ends_with("ia") || root.ends_with("oa") || oua {
        3
    } else if consonants_before_last_vowel(root) >= 2 || vowel_count(root) <= 1 {
        1
    } else {
        2
    }
}

struct Verb {
    root: String,
    object: Object,
    class: u8,
    weak: bool,
}

impl Verb {
    /// The root without its last vowel (class 2): kuepa → kuep, nemi →
    /// nen, piya → pix.
    fn dropped(&self) -> String {
        let mut s: String = self.root.chars().take(self.root.chars().count() - 1).collect();
        if s.ends_with('y') {
            s.pop();
            s.push('x');
        } else if s.ends_with('m') {
            s.pop();
            s.push('n');
        }
        s
    }

    /// The root without the final a (or ua) of class 3: tlaloua → tlalo,
    /// paleuia → paleui, ijtoa → ijto.
    fn short(&self) -> String {
        if self.class != 3 {
            return self.root.clone();
        }
        match self.root.strip_suffix("oua") {
            Some(s) => format!("{s}o"),
            None => self.root.chars().take(self.root.chars().count() - 1).collect(),
        }
    }

    fn preterite(&self) -> (String, &'static str, &'static str) {
        match self.class {
            1 => (self.root.clone(), "k", "kej"),
            2 => (self.dropped(), "", "kej"),
            3 => (self.short(), "j", "jkej"),
            _ => (self.root.clone(), "j", "jkej"),
        }
    }
}

const SUBJECT: [[&str; 3]; 2] = [["ni", "ti", ""], ["ti", "an", ""]];
/// The reflexive of each person: nimotlalo, timotlalo, notlaloua; titotlalo,
/// anmotlalo, notlalouaj.
const REFLEXIVE: [[&str; 3]; 2] = [["mo", "mo", "no"], ["to", "mo", "no"]];

fn build(verb: &Verb, form: Form, person: usize, plural: bool) -> Option<String> {
    let second = person == 1;
    let n = usize::from(plural);
    let (stem, sg, pl): (String, &str, &str) = match form {
        Form::Present => (verb.root.clone(), "", "j"),
        Form::Imperfect => (verb.root.clone(), "ya", "yaj"),
        Form::Preterite => verb.preterite(),
        Form::Future | Form::Prohibitive => (verb.short(), "s", "skej"),
        Form::Conditional => (verb.short(), "skiya", "skiyaj"),
        Form::Optative => (verb.short(), "", "kan"),
    };
    if form == Form::Prohibitive && !second {
        return None;
    }
    let subject = if form == Form::Optative && second { "xi" } else { SUBJECT[n][person] };
    let mut stem = format!("{stem}{}", if plural { pl } else { sg });
    let object = match verb.object {
        Object::None => String::new(),
        Object::Ki => {
            // ki- fuses with an i: ki + ijtoa → kîjtoa, ki + ita → kîta.
            if stem.starts_with('i') {
                stem = join("ki", &stem);
                String::new()
            } else if subject.ends_with(is_vowel) || stem.starts_with(is_vowel) {
                "k".into()
            } else {
                "ki".into()
            }
        }
        // tla + ijtoa → tlâjtoa: the a absorbs the i and takes the circumflex.
        Object::Tla if verb.weak && stem.starts_with('i') => {
            stem = absorb_weak("tla", &stem);
            String::new()
        }
        Object::Tla => "tla".into(),
        Object::Mo => REFLEXIVE[n][person].into(),
    };
    // Two k together are written jk, as in all our Tlajkuilolpamitl pages:
    // ti + k + kua → tijkua (the booklet writes kk: xikkita).
    // A subject before a vowel fuses with it: ni + ajsi → nâjsi.
    let word = join(subject, &join_equal(&object, &stem)).replace("kk", "jk");
    Some(match form {
        Form::Preterite => join_equal("o", &word),
        Form::Optative if !second => format!("ma {word}"),
        Form::Prohibitive => format!("maka {word}"),
        _ => word,
    })
}

fn normalize(verb: &str) -> std::result::Result<String, Error> {
    let w = to_sep(verb);
    if w.is_empty() {
        return Err(Error::EmptyVerb);
    }
    if !w.chars().all(|c| c.is_alphabetic()) || w.chars().count() > 40 || !w.chars().any(is_vowel) {
        return Err(Error::InvalidVerb);
    }
    Ok(w)
}

impl Conjugation {
    pub fn conjugate(&self, input: &str) -> std::result::Result<Conjugated, Error> {
        self.conjugate_with(input, &Options::default())
    }

    pub fn conjugate_with(&self, input: &str, opts: &Options) -> std::result::Result<Conjugated, Error> {
        let word = normalize(input)?;
        let forced = opts.kind().and_then(Object::from_kind);
        let entry = self
            .lexicon
            .iter()
            .find(|e| forced.is_none_or(|o| o == e.object) && (to_sep(&e.entry) == word || e.root == word));
        // A tla- verb typed with ki-: kikua «comerlo», kijtoa «decirlo».
        let with_ki = match (entry, forced) {
            (None, None | Some(Object::Ki)) => ["ki", "k"].iter().find_map(|p| {
                let rest = word.strip_prefix(p)?;
                self.lexicon.iter().find(|e| {
                    e.object == Object::Tla && (e.root == rest || (e.weak && e.root.strip_prefix('i') == Some(rest)))
                })
            }),
            _ => None,
        };
        let from_entry = |e: &Entry, object: Object| Verb {
            root: e.root.clone(),
            object,
            class: e.class.unwrap_or_else(|| infer_class(&e.root)),
            weak: e.weak,
        };
        let verb = match (entry, with_ki) {
            (Some(e), _) => from_entry(e, e.object),
            (None, Some(e)) => from_entry(e, Object::Ki),
            (None, None) => {
                let object = forced.unwrap_or_default();
                let root = match object {
                    Object::Ki => word.strip_prefix("ki").unwrap_or(&word).to_string(),
                    Object::Tla => word.strip_prefix("tla").unwrap_or(&word).to_string(),
                    Object::Mo => word.strip_prefix("mo").or(word.strip_prefix("no")).unwrap_or(&word).to_string(),
                    Object::None => word.clone(),
                };
                Verb { class: infer_class(&root), weak: false, object, root }
            }
        };

        let es_meaning = opts.es().map(str::to_string).or_else(|| match (entry, with_ki) {
            (Some(e), _) => e.es.clone(),
            (None, Some(e)) => e.es.as_ref().map(|m| if opts.english() { format!("{m} it") } else { format!("{m}lo") }),
            _ => None,
        });
        let es = |tense: &Tense, person: &Person, plural: bool| -> Option<String> {
            let meaning = es_meaning.as_deref()?;
            let p = person.es? + if plural { 3 } else { 0 };
            crate::gloss(opts, meaning, tense.es.as_ref()?, p, tense.negative)
        };

        let tables = self
            .tenses
            .iter()
            .map(|tense| Table {
                id: tense.id.clone(),
                group: tense.group.clone(),
                name: tense.name.clone(),
                description: tense.description.clone(),
                rows: self
                    .persons
                    .iter()
                    .enumerate()
                    .map(|(i, person)| {
                        let form = |plural| {
                            build(&verb, tense.form, i, plural).map(|w| {
                                if !tense.negative {
                                    w
                                } else if let Some(rest) = w.strip_prefix("ma ") {
                                    format!("ma amo {rest}")
                                } else {
                                    format!("amo {w}")
                                }
                            })
                        };
                        let (sg, pl) = (form(false), form(true));
                        Row {
                            person: person.label.clone(),
                            clitic: String::new(),
                            es_singular: sg.as_ref().and_then(|_| es(tense, person, false)),
                            es_plural: pl.as_ref().and_then(|_| es(tense, person, true)),
                            singular: sg.unwrap_or_default(),
                            plural: pl,
                            ..Default::default()
                        }
                    })
                    .collect(),
            })
            .collect();

        Ok(Conjugated {
            root: entry.map(|e| e.entry.clone()).unwrap_or(word),
            known: entry.or(with_ki).is_some(),
            meaning: entry.map(|e| e.meaning.clone()).or(es_meaning),
            note: entry.and_then(|e| e.note.clone()),
            tables,
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guerrero() -> Conjugation {
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../../data/languages/guerrero.json")).unwrap();
        serde_json::from_value(raw["conjugation"].clone()).unwrap()
    }

    fn forms(verb: &str, tense: &str, person: usize) -> (String, String) {
        let r = guerrero().conjugate(verb).unwrap();
        let t = r.tables.iter().find(|t| t.id == tense).unwrap();
        let row = &t.rows[person];
        (row.singular.clone(), row.plural.clone().unwrap_or_default())
    }

    #[test]
    fn the_present_is_the_entry() {
        let c = guerrero();
        for e in &c.lexicon {
            let r = c.conjugate(&e.entry).unwrap();
            assert!(r.known, "{}", e.entry);
            assert_eq!(r.tables[0].rows[2].singular, e.entry, "{}", e.entry);
        }
    }

    /// Forms that appear in the readings of Nijpoua iuan nitlajkuiloua nauatl.
    #[test]
    fn forms_from_the_readings() {
        assert_eq!(forms("kipiya", "present", 0), ("nikpiya".into(), "tikpiyaj".into()));
        assert_eq!(forms("kipiya", "present", 1).1, "ankipiyaj");
        assert_eq!(forms("kipiya", "imperfect", 2).0, "kipiyaya");
        assert_eq!(forms("kipiya", "conditional", 0).0, "nikpiyaskiya");
        assert_eq!(forms("kipiya", "future", 0).1, "tikpiyaskej");
        assert_eq!(forms("kita", "preterite", 2), ("okîtak".into(), "okîtakej".into()));
        assert_eq!(forms("kita", "optative", 1).0, "xikîta");
        assert_eq!(forms("kisa", "preterite", 2).0, "okis");
        assert_eq!(forms("uetska", "preterite", 2).0, "ouetskak");
        assert_eq!(forms("kimaka", "preterite", 2).0, "okimakak");
        assert_eq!(forms("kalaki", "preterite", 2).0, "okalak");
        assert_eq!(forms("kineki", "preterite", 2).0, "okinek");
        assert_eq!(forms("ajsi", "preterite", 2).1, "oajsikej");
        assert_eq!(forms("tlakua", "preterite", 2).0, "otlakuaj");
        assert_eq!(forms("kipaleuia", "preterite", 2).1, "okipaleuijkej");
        assert_eq!(forms("tlajkuiloua", "future", 1).0, "titlâjkuilos");
        assert_eq!(forms("tlajkuiloua", "optative", 1).0, "xitlâjkuilo");
        assert_eq!(forms("tlajkuiloua", "prohibitive", 1).0, "maka titlâjkuilos");
        assert_eq!(forms("ajsi", "present", 0).0, "nâjsi");
        assert_eq!(forms("ajsi", "optative", 1).0, "xâjsi");
        assert_eq!(forms("tlajtoa", "present", 0).0, "nitlâjtoa");
        assert_eq!(forms("kijtoa", "present", 0).0, "nikîjtoa");
        assert_eq!(forms("tlapiya", "present", 0).0, "nitlapiya");
        assert_eq!(forms("tlaita", "preterite", 2).0, "otlaitak");
        assert_eq!(forms("kimakasi", "neg-present", 0).0, "amo nikmakasi");
        assert_eq!(forms("nemi", "imperfect", 2).1, "nemiyaj");
    }

    /// The reflexive: nimo-, timo-, no-; tito-, anmo-, no-.
    #[test]
    fn reflexive() {
        assert_eq!(forms("notlaloua", "present", 2), ("notlaloua".into(), "notlalouaj".into()));
        assert_eq!(forms("notlaloua", "preterite", 2), ("onotlaloj".into(), "onotlalojkej".into()));
        assert_eq!(forms("notlaloua", "preterite", 0).0, "onimotlaloj");
        assert_eq!(forms("notlaloua", "future", 2).0, "notlalos");
        assert_eq!(forms("nokuepa", "preterite", 2).0, "onokuep");
        assert_eq!(forms("nokuepa", "optative", 1).0, "ximokuepa");
        assert_eq!(forms("nokuepa", "present", 0).1, "titokuepaj");
        assert_eq!(forms("nokuepa", "present", 1).1, "anmokuepaj");
    }

    #[test]
    fn typed_with_ki() {
        let c = guerrero();
        let r = c.conjugate("kijtoa").unwrap();
        assert!(r.known);
        assert_eq!(r.tables[0].rows[0].singular, "nikîjtoa");
        let pret = r.tables.iter().find(|t| t.id == "preterite").unwrap();
        assert_eq!(pret.rows[2].singular, "okîjtoj");
        assert_eq!(c.conjugate("kikua").unwrap().tables[0].rows[1].singular, "tijkua");
        assert_eq!(to_sep("tlahtoa"), "tlajtoa");
        assert_eq!(to_sep("quipiya"), "kipiya");
        assert_eq!(to_sep("notlalohua"), "notlaloua");
    }
}
