//! Conjugation for the Nahuatl of the bishopric of Guadalajara and the Bajío,
//! now extinct, after Jerónimo Tomás de Aquino Cortés y Zedeño, *Arte,
//! vocabulario y confessionario en el idioma mexicano, como se usa en el
//! obispado de Guadalaxara* (1765). Written in the SEP spelling
//! (Tlajkuilolpamitl) with ł for tl: łâjtoua «hablar».
//!
//! ```text
//! subject  object  verb     tense / plural
//!  ti       —      łasojła  lo               tiłasojłalo  «nosotros amamos»
//!  o ti     —      łasojła  jke              otiłasojłajke «nosotros amamos (ya)»
//! ```
//!
//! Its plural takes -lo where the central variants take -j (Cortés y Zedeño,
//! p. 14), the past keeps the o- and the whole verb in the singular
//! (oniłasojła), and mo- is the reflexive of every person (nimotilana).
//! Verbs that end in two vowels (kochia, yolia, łajtoua) lose the last one
//! in every tense but the present singular and the imperfect singular
//! (p. 17): nikochis, onikochi.

use serde::{Deserialize, Serialize};

use crate::circumflex::{join, join_equal};
use crate::conjugate::{Error, Options, Person, Result as Conjugated, Row, Table};
use crate::spanish;

/// The object (or reflexive) prefix a verb takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Object {
    /// Intransitive: nichoka.
    #[default]
    None,
    /// 3rd person «lo»: nikchiua (nic-, tic-, qui-; xic-).
    Ki,
    /// The indefinite ła- «algo», part of the verb as listed: łachiua.
    #[serde(rename = "ła", alias = "la")]
    La,
    /// Reflexive mo-, the same for every person: nimotaloua.
    Mo,
}

impl Object {
    fn from_kind(kind: &str) -> Option<Object> {
        Some(match kind {
            "none" => Object::None,
            "ki" => Object::Ki,
            "ła" | "la" => Object::La,
            "mo" => Object::Mo,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    /// niłasojła, tiłasojłalo
    Present,
    /// niłasojłayaya, tiłasojłaloyaya
    Imperfect,
    /// oniłasojła, otiłasojłajke
    Preterite,
    /// oniłasojłayaya, otiłasojłaloyaya
    Pluperfect,
    /// niłasojłas, tiłasojłaske
    Future,
    /// niłasojłaskiyaya, tiłasojłaloskiyaya (pretérito imperfecto de subjuntivo)
    Conditional,
    /// xiłasojła, xiłasojłaka
    Imperative,
    /// ma niłasojła, ma tiłasojłaka
    Optative,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tense {
    pub id: String,
    pub group: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub form: Form,
    /// amo + form (ma amo in the optative).
    #[serde(default)]
    pub negative: bool,
    #[serde(default)]
    pub es: Option<spanish::Es>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    /// Citation form, the 3rd person singular of the present: "łasojła",
    /// "kochia", "łachiua".
    pub entry: String,
    /// The verb without the object prefix: "chiua" for łachiua.
    pub root: String,
    #[serde(default)]
    pub object: Object,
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

/// Writes a verb typed in the SEP spelling with tl, or in the old spelling
/// of the grammar (tlaçotla, cochia, iolia), in this one: tl becomes ł,
/// c/qu k, hu u, tz ts, ç/z s. The saltillo the old spelling leaves out
/// is not guessed (tlaçotla → łasoła, not łasojła).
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
            ('t', Some('l')) => ("ł", 2),
            ('c', Some('h')) => ("ch", 2),
            ('q', Some('u')) => ("k", 2),
            ('h', Some('u')) | ('u', Some('h')) => ("u", 2),
            ('t', Some('s')) | ('t', Some('z')) => ("ts", 2),
            ('c', _) => ("k", 1),
            ('w', _) => ("u", 1),
            // The old i before a vowel at the start is y: iolia → yolia.
            ('i', Some(n)) if i == 0 && is_vowel(n) => ("y", 1),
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

struct Verb {
    root: String,
    object: Object,
}

impl Verb {
    /// The stem that drops the last vowel of a verb ending in two vowels
    /// (p. 17): kochia → kochi, łajtoua → łajto.
    fn short(&self) -> String {
        let r = &self.root;
        if let Some(s) = r.strip_suffix("oua") {
            format!("{s}o")
        } else if r.ends_with("ia") || r.ends_with("oa") || r.ends_with("ea") {
            r[..r.len() - 1].to_string()
        } else {
            r.clone()
        }
    }

    /// The verb and its endings for a form: (stem, singular, plural).
    fn parts(&self, form: Form) -> (String, String, String, String) {
        let r = self.root.clone();
        let s = self.short();
        // (singular stem, singular ending, plural stem, plural ending)
        let t = |a: &str, b: &str, c: &str, d: &str| (a.to_string(), b.to_string(), c.to_string(), d.to_string());
        match form {
            Form::Present => t(&r, "", &s, "lo"),
            Form::Imperfect => t(&r, "yaya", &s, "loyaya"),
            // The c of the plural joins the -ke: otiłasojłakke, written jk.
            Form::Preterite => t(&s, "", &s, "kke"),
            Form::Pluperfect => t(&s, "yaya", &s, "loyaya"),
            Form::Future => t(&s, "s", &s, "ske"),
            Form::Conditional => t(&s, "skiyaya", &s, "loskiyaya"),
            Form::Imperative => t(&s, "", &s, "ka"),
            Form::Optative => t(&r, "", &s, "ka"),
        }
    }
}

/// Subject prefix by person row (0 = 1st, 1 = 2nd, 2 = 3rd).
fn subject(person: usize, plural: bool) -> &'static str {
    match (person, plural) {
        (0, false) => "ni",
        (0, true) => "ti",
        (1, false) => "ti",
        (1, true) => "an",
        _ => "",
    }
}

fn build(verb: &Verb, form: Form, person: usize, plural: bool) -> Option<String> {
    let (sg_stem, sg, pl_stem, pl) = verb.parts(form);
    let (stem, ending) = if plural { (pl_stem, pl) } else { (sg_stem, sg) };
    let core = format!("{stem}{ending}");
    let second = person == 1;
    let subj = match form {
        // xi- for tú and ustedes; the imperative has no other persons.
        Form::Imperative if !second => return None,
        Form::Imperative => "xi".to_string(),
        // ma xi + an- in the plural: ma xianłasojłaka (p. 15).
        Form::Optative if second && plural => "xian".to_string(),
        _ => subject(person, plural).to_string(),
    };
    let object = match verb.object {
        Object::None | Object::La => "",
        // No word starts with j: here it had an i, which ki- absorbs
        // (nikîjtoua «lo digo»).
        Object::Ki if core.starts_with('j') => "kî",
        // ki- fuses with an i: ki + ita → kîta.
        Object::Ki if core.starts_with('i') => "ki",
        // nik-, tik-, ki-, ankik-: k after the subject's vowel.
        Object::Ki if subj.ends_with(is_vowel) => "k",
        Object::Ki => "ki",
        Object::Mo => "mo",
    };
    // A vowel that absorbs another takes the circumflex: ni + ajsi → nâjsi.
    let word = join(&subj, &join(object, &core)).replace("kk", "jk");
    Some(match form {
        Form::Preterite | Form::Pluperfect => join_equal("o", &word),
        Form::Optative => format!("ma {word}"),
        _ => word,
    })
}

fn negate(word: String) -> String {
    match word.strip_prefix("ma ") {
        Some(rest) => format!("ma amo {rest}"),
        None => format!("amo {word}"),
    }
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
        // A ła- verb typed with ki-: kichiua → «hacerlo».
        let with_ki = match (entry, forced) {
            (None, None | Some(Object::Ki)) => word
                .strip_prefix("ki")
                .and_then(|rest| self.lexicon.iter().find(|e| e.object == Object::La && e.root == rest)),
            _ => None,
        };
        let verb = match (entry, with_ki) {
            (Some(e), _) => Verb { root: e.root.clone(), object: e.object },
            (None, Some(e)) => Verb { root: e.root.clone(), object: Object::Ki },
            (None, None) => {
                let object = forced.unwrap_or_default();
                let root = match object {
                    Object::Ki => word.strip_prefix("ki").unwrap_or(&word).to_string(),
                    Object::Mo => word.strip_prefix("mo").unwrap_or(&word).to_string(),
                    _ => word.clone(),
                };
                Verb { root, object }
            }
        };
        // The ła- of the listed verbs is part of the root.
        let verb = match (verb.object, entry) {
            (Object::La, Some(e)) => Verb { root: e.entry.clone(), object: Object::None },
            _ => verb,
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
                            build(&verb, tense.form, i, plural).map(|w| if tense.negative { negate(w) } else { w })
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

    fn bajio() -> Conjugation {
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../../data/languages/bajio.json")).unwrap();
        serde_json::from_value(raw["conjugation"].clone()).unwrap()
    }

    /// (singular, plural) of a tense for a person (0 = 1st, 1 = 2nd, 2 = 3rd).
    fn forms(verb: &str, tense: &str, person: usize) -> (String, String) {
        let r = bajio().conjugate(verb).unwrap();
        let t = r.tables.iter().find(|t| t.id == tense).unwrap();
        let row = &t.rows[person];
        (row.singular.clone(), row.plural.clone().unwrap_or_default())
    }

    #[test]
    fn spelling() {
        assert_eq!(to_sep("tlaçotla"), "łasoła");
        assert_eq!(to_sep("cochia"), "kochia");
        assert_eq!(to_sep("iolia"), "yolia");
        assert_eq!(to_sep("Łajtoua"), "łajtoua");
        assert_eq!(to_sep("tlajtohua"), "łajtoua");
    }

    #[test]
    fn the_present_is_the_entry() {
        let c = bajio();
        for e in &c.lexicon {
            let r = c.conjugate(&e.entry).unwrap();
            assert!(r.known, "{}", e.entry);
            assert_eq!(r.tables[0].rows[2].singular, e.entry, "{}", e.entry);
        }
    }

    /// The model verb tlaçotla, Cortés y Zedeño pp. 14–15.
    #[test]
    fn model_verb() {
        assert_eq!(forms("łasojła", "present", 0), ("niłasojła".into(), "tiłasojłalo".into()));
        assert_eq!(forms("łasojła", "present", 1), ("tiłasojła".into(), "anłasojłalo".into()));
        assert_eq!(forms("łasojła", "present", 2), ("łasojła".into(), "łasojłalo".into()));
        assert_eq!(forms("łasojła", "imperfect", 0), ("niłasojłayaya".into(), "tiłasojłaloyaya".into()));
        assert_eq!(forms("łasojła", "preterite", 0), ("oniłasojła".into(), "otiłasojłajke".into()));
        assert_eq!(forms("łasojła", "preterite", 2), ("ołasojła".into(), "ołasojłajke".into()));
        assert_eq!(forms("łasojła", "pluperfect", 1), ("otiłasojłayaya".into(), "oanłasojłaloyaya".into()));
        assert_eq!(forms("łasojła", "future", 0), ("niłasojłas".into(), "tiłasojłaske".into()));
        assert_eq!(forms("łasojła", "conditional", 0), ("niłasojłaskiyaya".into(), "tiłasojłaloskiyaya".into()));
        assert_eq!(forms("łasojła", "imperative", 1), ("xiłasojła".into(), "xiłasojłaka".into()));
        assert_eq!(forms("łasojła", "optative", 0), ("ma niłasojła".into(), "ma tiłasojłaka".into()));
        assert_eq!(forms("łasojła", "optative", 1).1, "ma xianłasojłaka");
        assert_eq!(forms("łasojła", "neg-optative", 2).0, "ma amo łasojła");
    }

    /// Verbs ending in two vowels lose the last one (p. 17).
    #[test]
    fn two_vowels() {
        assert_eq!(forms("yolia", "imperfect", 0), ("niyoliayaya".into(), "tiyoliloyaya".into()));
        assert_eq!(forms("yolia", "future", 0).0, "niyolis");
        assert_eq!(forms("yolia", "preterite", 0).0, "oniyoli");
        assert_eq!(forms("neknemia", "pluperfect", 0), ("onineknemiyaya".into(), "otineknemiloyaya".into()));
        assert_eq!(forms("kochia", "future", 1).0, "tikochis");
        assert_eq!(forms("łakakia", "future", 0), ("niłakakis".into(), "tiłakakiske".into()));
        assert_eq!(forms("motaloua", "future", 0).0, "nimotalos");
        assert_eq!(forms("choka", "imperfect", 0).0, "nichokayaya");
    }

    #[test]
    fn objects() {
        // mo- for every person: nimotilana, timotilanalo, anmotilanalo.
        assert_eq!(forms("motilana", "present", 0), ("nimotilana".into(), "timotilanalo".into()));
        assert_eq!(forms("motilana", "present", 1).1, "anmotilanalo");
        assert_eq!(forms("motilana", "imperative", 1).0, "ximotilana");
        // ki-: ticchihua, oticchihua.
        let c = bajio();
        let r = c.conjugate("kichiua").unwrap();
        assert!(r.known);
        assert_eq!(r.tables[0].rows[1].singular, "tikchiua");
        assert_eq!(r.tables[0].rows[1].es_singular.as_deref(), Some("tú lo haces"));
        assert_eq!(forms("kichiua", "preterite", 1).0, "otikchiua");
        assert_eq!(forms("kichiua", "imperative", 1).0, "xikchiua");
        assert_eq!(forms("kijtoua", "present", 0).0, "nikîjtoua");
        assert_eq!(forms("łajtoua", "future", 0).0, "niłâjtos");
        assert_eq!(forms("kineltoka", "future", 1).0, "tikneltokas");
    }
}
