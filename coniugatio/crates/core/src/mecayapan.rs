//! Conjugation for the Nahuatl of Mecayapan and Tatahuicapan, Veracruz
//! (melajtajtol, NHX), following Carl Wolgemuth, *Gramática náhuatl
//! (melaꞌtájtôl) de los municipios de Mecayapan y Tatahuicapan de Juárez,
//! Veracruz* (ILV, 2.ª ed., 2002), adapted to the SEP spelling
//! (Tlajkuilolpamitl): k for c/qu, u for hu, ts for tz, and j for both the
//! aspiration (ILV j) and the glottal stop (ILV ¬). Long vowels and accents
//! are not written.
//!
//! ```text
//! subject  object  verb   tense / plural
//!  ni       k      ita     s                nikitas   «lo veré»     (§5.2, §2.4)
//!  ti       k      ita     skej             tikitaskej «lo veremos»
//! ```
//!
//! There is no o- in the past. The tense endings depend on the verb's
//! conjugation (§2–4): 1 kisa (-a, future -as), 2 kochi (-i), 3 maltia (-ia,
//! future -ij), 4 temoua (-oua, future -oj), 5 takua (-a, future -aj).

use serde::{Deserialize, Serialize};

use crate::conjugate::{Error, Options, Person, Result as Conjugated, Row, Table};
use crate::spanish;

/// The object (or reflexive) prefix a verb takes (§5.2.2, §9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Object {
    /// Intransitive: nikochi.
    #[default]
    None,
    /// 3rd person «lo»: nikita (qui-, c-).
    Ki,
    /// The generalizing ta- «algo»: nitakua (§9.2).
    Ta,
    /// Reflexive mo-, the same for every person: nimotalia (§9.4).
    Mo,
}

impl Object {
    fn from_kind(kind: &str) -> Option<Object> {
        Some(match kind {
            "none" => Object::None,
            "ki" => Object::Ki,
            "ta" => Object::Ta,
            "mo" => Object::Mo,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    /// nikita, nikitaj (§2.4)
    Present,
    /// nikitas, nikitaskej
    Future,
    /// nikitaya, nikitayaj (pretérito imperfecto)
    Imperfect,
    /// nikitaj, nikitakej (pretérito perfecto: the result lasts)
    Preterite,
    /// nikitaka, nikitakaj (pretérito transitorio: the result was undone)
    Transitory,
    /// nikitati: goes to do it (§11)
    Going,
    /// nikitato: went to do it
    Went,
    /// nikitatoya: went, did it and came back
    #[serde(rename = "went_back")]
    WentBack,
    /// nikitaki: comes to do it
    Coming,
    /// nikitako: came to do it
    Came,
    /// nikitakoya: came, did it and left
    #[serde(rename = "came_back")]
    CameBack,
    /// manikita, xikita, xikitakan (imperativo-subjuntivo, §12.2)
    Imperative,
    /// nikitasneki: wants to do it (desiderativo, §12.3)
    Desiderative,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tense {
    pub id: String,
    pub group: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub form: Form,
    /// a- (or amo in the imperative) + form.
    #[serde(default)]
    pub negative: bool,
    #[serde(default)]
    pub es: Option<spanish::Es>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    /// Citation form, the 3rd person singular of the present with its
    /// object: "kita", "tajtoua", "kochi".
    pub entry: String,
    /// The verb without prefixes: "ita", "ijtoua", "kochi".
    pub root: String,
    #[serde(default)]
    pub object: Object,
    /// Conjugation 1–5; inferred from the ending when missing (-ia → 3,
    /// -oua → 4, -i → 2, -a → 1).
    #[serde(default)]
    pub class: Option<u8>,
    /// The verb starts with an i that a prefix vowel absorbs:
    /// ta + ijtoua → tajtoua.
    #[serde(default)]
    pub weak: bool,
    /// Irregular preterite stem, singular and plural (§18.2): chiua →
    /// "chij", "chijkej".
    #[serde(default)]
    pub past: Option<String>,
    #[serde(default)]
    pub past_plural: Option<String>,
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

// ---------- spelling ----------

fn is_vowel(c: char) -> bool {
    "aeio".contains(c)
}

/// Writes a verb typed in the ILV or community spelling (quîsa, tajtohua,
/// tacuâj, kijtowaj, kikowaꞌ) in the SEP spelling used here (kisa, tajtoua,
/// takuaj, kijtouaj, kikouaj).
pub fn to_sep(text: &str) -> String {
    let mut s = String::new();
    for c in text.trim().to_lowercase().chars() {
        let c = match c {
            'â' | 'á' | 'à' | 'ä' | 'ã' => 'a',
            'ê' | 'é' | 'è' | 'ë' | 'ẽ' => 'e',
            'î' | 'í' | 'ì' | 'ï' | 'ĩ' => 'i',
            'ô' | 'ó' | 'ò' | 'ö' | 'õ' => 'o',
            'û' | 'ú' | 'ù' | 'ü' => 'u',
            'ÿ' => 'y',
            '¬' | '\'' | '’' | 'ʼ' | 'ꞌ' | 'ʔ' => 'j',
            // Softened between vowels, but written as the plain consonant:
            // dadapotij → tatapotij (g is handled below, with gu).
            'b' => 'u',
            'd' => 't',
            // combining marks: the line under long vowels (a̱), accents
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
        match (c, next) {
            ('c', Some('h')) => {
                out.push_str("ch");
                i += 2;
            }
            // g is written k: kimaga → kimaka; yeguin → yekin.
            ('g', Some('u')) if matches!(chars.get(i + 2), Some('e' | 'i')) => {
                out.push('k');
                i += 2;
            }
            ('g', _) => {
                out.push('k');
                i += 1;
            }
            ('q', Some('u')) => {
                out.push('k');
                i += 2;
            }
            ('h', Some('u')) | ('u', Some('h')) => {
                out.push('u');
                i += 2;
            }
            ('c', _) => {
                out.push('k');
                i += 1;
            }
            ('w', _) => {
                out.push('u');
                i += 1;
            }
            ('t', Some('z')) => {
                out.push_str("ts");
                i += 2;
            }
            ('z', _) => {
                out.push('s');
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

fn drop_end(s: &str, n: usize) -> String {
    s.chars().take(s.chars().count().saturating_sub(n)).collect()
}

/// Conjugation from the ending of the present (§3.1.1–4.3.1). The 5th
/// (takua, future takuaj) and 1st conjugations with -ia (kipia, future
/// kipias) or -oua (takoua) can't be told apart: they come from the
/// lexicon.
fn infer_class(root: &str) -> u8 {
    if root.ends_with("ia") {
        3
    } else if root.ends_with("oua") {
        4
    } else if root.ends_with('i') {
        2
    } else {
        1
    }
}

struct Verb {
    root: String,
    object: Object,
    class: u8,
    weak: bool,
    past: Option<(String, Option<String>)>,
}

impl Verb {
    /// The stem of the 3rd and 4th conjugations without -a / -ua
    /// (maltia → malti, temoua → temo); the root for the others. Used in the
    /// future, the directional tenses and the imperative.
    fn short(&self) -> String {
        match self.class {
            3 => drop_end(&self.root, 1),
            4 => drop_end(&self.root, 2),
            _ => self.root.clone(),
        }
    }

    /// The stem and the singular and plural endings of a form.
    fn parts(&self, form: Form) -> (String, String, String) {
        let r = self.root.clone();
        let s = self.short();
        let t = |stem: &str, sg: &str, pl: &str| (stem.to_string(), sg.to_string(), pl.to_string());
        let group_a = self.class <= 2;
        match form {
            Form::Present => t(&r, "", "j"),
            Form::Future if group_a => t(&r, "s", "skej"),
            Form::Future => t(&s, "j", "skej"),
            Form::Imperfect => match self.class {
                2 => t(&r, "aya", "ayaj"),
                3 => t(&s, "aya", "ayaj"),
                _ => t(&r, "ya", "yaj"),
            },
            Form::Preterite => {
                if let Some((sg, pl)) = &self.past {
                    let pl = pl.clone().unwrap_or_else(|| format!("{r}kej"));
                    return (String::new(), sg.clone(), pl);
                }
                if group_a {
                    t(&r, "j", "kej")
                } else {
                    t(&s, "j", "jkej")
                }
            }
            Form::Transitory if group_a => t(&r, "ka", "kaj"),
            Form::Transitory => t(&s, "jka", "jkaj"),
            Form::Going => t(&s, "ti", "tij"),
            Form::Went => t(&s, "to", "toj"),
            Form::WentBack => t(&s, "toya", "toyaj"),
            Form::Coming => t(&s, "ki", "kij"),
            Form::Came => t(&s, "ko", "koj"),
            Form::CameBack => t(&s, "koya", "koyaj"),
            Form::Imperative => t(&s, "", "kan"),
            Form::Desiderative => match self.class {
                1 | 2 => t(&format!("{r}sneki"), "", "j"),
                _ => t(&format!("{s}jneki"), "", "j"),
            },
        }
    }
}

/// The subject prefix of each row (§5.2.1): "1" is ni- (yo) and, in the
/// plural, ti- …-j (nosotros with you); "1x" has only a plural, ni- …-j
/// (nosotros without you); "2" is ti- / an- …-j; "3" has none.
fn subject(person: &str, plural: bool) -> Option<&'static str> {
    Some(match (person, plural) {
        ("1", false) => "ni",
        ("1", true) => "ti",
        ("1x", false) => return None,
        ("1x", true) => "ni",
        ("2", false) => "ti",
        ("2", true) => "an",
        _ => "",
    })
}

fn build(verb: &Verb, form: Form, person: &str, plural: bool) -> Option<String> {
    let mut subj = subject(person, plural)?.to_string();
    let second = person == "2";
    let (stem, sg, pl) = verb.parts(form);
    let imperative = form == Form::Imperative;
    // The imperative-subjunctive: xi- replaces the subject of the 2nd
    // person; ma- goes before the others (§12.2).
    if imperative && second {
        subj = "xi".into();
    }
    // The verb with its object, or the whole word when the preterite is
    // irregular (its stem is in the ending).
    let rest_starts_with_vowel;
    let body = {
        // With an irregular preterite the stem is empty and the ending is
        // the whole verb.
        let core = format!("{stem}{}", if plural { &pl } else { &sg });
        let (object, core) = match verb.object {
            Object::None => (String::new(), core),
            // ki- keeps its i before a weak verb (nikijlij «le dije»); it is k-
            // before a vowel (nikita) and after the subject's vowel
            // (nikchiuas, tikmati); k + k is written jk (nijkua).
            Object::Ki if verb.weak => ("ki".to_string(), core.strip_prefix('i').unwrap_or(&core).to_string()),
            Object::Ki => {
                let after_vowel = subj.ends_with(is_vowel);
                let before_vowel = core.starts_with(is_vowel);
                (if after_vowel || before_vowel { "k" } else { "ki" }.to_string(), core)
            }
            Object::Ta | Object::Mo => {
                let p = if verb.object == Object::Ta { "ta" } else { "mo" };
                // A weak i is absorbed by the prefix vowel, which takes the
                // circumflex: ta + ijtoua → tâjtoua.
                if verb.weak {
                    (String::new(), crate::circumflex::absorb_weak(p, &core))
                } else {
                    (p.to_string(), core)
                }
            }
        };
        let body = format!("{object}{core}");
        rest_starts_with_vowel = body.starts_with(is_vowel);
        body
    };
    // Before a vowel, an is am (amasij) and the i of ni-, ti-, xi- drops,
    // leaving the circumflex: ni + asi → nâsi, ti + asi → tâsi.
    if rest_starts_with_vowel && subj == "an" {
        subj = "am".into();
    }
    // Two k together are written jk: ni + k + kua → nijkua «lo como».
    let word = crate::circumflex::join(&subj, &body).replace("kk", "jk");
    // ma is written apart: ma kita «que lo vea» (xi- is a prefix: xikita).
    Some(if imperative && !second { format!("ma {word}") } else { word })
}

/// Negation (§16.7): a- before the verb in the indicative (anikasij «no lo
/// encontré»); ayaj before a verb that starts with a vowel; amo in the
/// imperative, after ma: amo xikita, ma amo kita.
fn negate(word: String, form: Form) -> String {
    if form == Form::Imperative {
        match word.strip_prefix("ma ") {
            Some(rest) => format!("ma amo {rest}"),
            None => format!("amo {word}"),
        }
    } else if word.starts_with(is_vowel) {
        format!("ayaj {word}")
    } else {
        format!("a{word}")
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
        // A ta- verb typed with ki- (kijtoua, kikua): same root, with «lo».
        let with_ki = match (entry, forced) {
            (None, None | Some(Object::Ki)) => ["ki", "k"].iter().find_map(|p| {
                let rest = word.strip_prefix(p)?;
                self.lexicon.iter().find(|e| {
                    e.object == Object::Ta && (e.root == rest || (e.weak && e.root.strip_prefix('i') == Some(rest)))
                })
            }),
            _ => None,
        };
        let from_entry = |e: &Entry, object: Object| Verb {
            root: e.root.clone(),
            object,
            class: e.class.unwrap_or_else(|| infer_class(&e.root)),
            weak: e.weak,
            // Written without the object prefix: chij, chijkej.
            past: e.past.clone().map(|p| (p, e.past_plural.clone())),
        };
        let verb = match (entry, with_ki) {
            (Some(e), _) => from_entry(e, e.object),
            (None, Some(e)) => from_entry(e, Object::Ki),
            (None, None) => Verb {
                class: infer_class(&word),
                weak: false,
                object: forced.unwrap_or_default(),
                root: word.clone(),
                past: None,
            },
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
                    .map(|person| {
                        let form = |plural| {
                            build(&verb, tense.form, &person.id, plural)
                                .map(|w| if tense.negative { negate(w, tense.form) } else { w })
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

    fn mecayapan() -> Conjugation {
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../../data/languages/mecayapan.json")).unwrap();
        serde_json::from_value(raw["conjugation"].clone()).unwrap()
    }

    /// (singular, plural) of a tense for a person row.
    fn forms(verb: &str, tense: &str, person: usize) -> (String, Option<String>) {
        let r = mecayapan().conjugate(verb).unwrap();
        let t = r.tables.iter().find(|t| t.id == tense).unwrap();
        let row = &t.rows[person];
        (row.singular.clone(), row.plural.clone())
    }

    fn third(verb: &str, tense: &str) -> (String, String) {
        let (sg, pl) = forms(verb, tense, 3);
        (sg, pl.unwrap())
    }

    #[test]
    fn spelling() {
        assert_eq!(to_sep("quîsa"), "kisa");
        assert_eq!(to_sep("tajtohua"), "tajtoua");
        assert_eq!(to_sep("tacua¬"), "takuaj");
        assert_eq!(to_sep("mâltiá"), "maltia");
        assert_eq!(to_sep("tzajtzi"), "tsajtsi");
        assert_eq!(to_sep("kijtowaj"), "kijtouaj");
        assert_eq!(to_sep("quichîhua"), "kichiua");
        assert_eq!(to_sep("quimaga¬"), "kimakaj");
        assert_eq!(to_sep("yeguin"), "yekin");
        assert_eq!(to_sep("dadapoti¬"), "tatapotij");
    }

    #[test]
    fn the_present_is_the_entry() {
        let c = mecayapan();
        for e in &c.lexicon {
            let r = c.conjugate(&e.entry).unwrap();
            assert!(r.known, "{}", e.entry);
            assert_eq!(r.tables[0].rows[3].singular, e.entry, "{}", e.entry);
        }
    }

    /// The model verbs of chapters 3 and 4 (Wolgemuth §3–4).
    #[test]
    fn five_conjugations() {
        // 1: mopata
        assert_eq!(third("mopata", "future"), ("mopatas".into(), "mopataskej".into()));
        assert_eq!(third("mopata", "imperfect"), ("mopataya".into(), "mopatayaj".into()));
        assert_eq!(third("mopata", "preterite"), ("mopataj".into(), "mopatakej".into()));
        assert_eq!(third("mopata", "transitory"), ("mopataka".into(), "mopatakaj".into()));
        // 2: tisi
        assert_eq!(third("tisi", "future"), ("tisis".into(), "tisiskej".into()));
        assert_eq!(third("tisi", "imperfect"), ("tisiaya".into(), "tisiayaj".into()));
        assert_eq!(third("tisi", "preterite"), ("tisij".into(), "tisikej".into()));
        // 3: maltia
        assert_eq!(third("maltia", "present"), ("maltia".into(), "maltiaj".into()));
        assert_eq!(third("maltia", "future"), ("maltij".into(), "maltiskej".into()));
        assert_eq!(third("maltia", "imperfect"), ("maltiaya".into(), "maltiayaj".into()));
        assert_eq!(third("maltia", "preterite"), ("maltij".into(), "maltijkej".into()));
        assert_eq!(third("maltia", "transitory"), ("maltijka".into(), "maltijkaj".into()));
        // 4: tajtoua
        assert_eq!(third("tâjtoua", "future"), ("tâjtoj".into(), "tâjtoskej".into()));
        assert_eq!(third("tâjtoua", "imperfect"), ("tâjtouaya".into(), "tâjtouayaj".into()));
        assert_eq!(third("tâjtoua", "preterite"), ("tâjtoj".into(), "tâjtojkej".into()));
        // 5: takua
        assert_eq!(third("takua", "future"), ("takuaj".into(), "takuaskej".into()));
        assert_eq!(third("takua", "preterite"), ("takuaj".into(), "takuajkej".into()));
        assert_eq!(third("takua", "transitory"), ("takuajka".into(), "takuajkaj".into()));
    }

    #[test]
    fn persons() {
        // nikochi, tikochi; nikochij (excl.), tikochij (incl.), ankochij
        assert_eq!(forms("kochi", "present", 0), ("nikochi".into(), Some("tikochij".into())));
        assert_eq!(forms("kochi", "present", 1), ("".into(), Some("nikochij".into())));
        assert_eq!(forms("kochi", "present", 2), ("tikochi".into(), Some("ankochij".into())));
        // Before a vowel: nasi, tasi, amasij.
        assert_eq!(forms("asi", "present", 0).0, "nâsi");
        assert_eq!(forms("asi", "present", 2), ("tâsi".into(), Some("amasij".into())));
        // ki-: kita, nikita, tikmati, nikchiua; reflexive mo- for everyone.
        assert_eq!(forms("kita", "present", 0).0, "nikita");
        assert_eq!(forms("kimati", "present", 2).0, "tikmati");
        assert_eq!(forms("kichiua", "future", 0).0, "nikchiuas");
        assert_eq!(forms("motalia", "present", 0).0, "nimotalia");
        assert_eq!(forms("motalia", "present", 2).1.unwrap(), "anmotaliaj");
        // A weak verb keeps ki-: nikijlia; ta + ijtoua → tajtoua.
        assert_eq!(forms("kijtoua", "present", 3).0, "kijtoua");
        assert_eq!(forms("kijtoua", "present", 0).0, "nikijtoua");
    }

    /// Irregular preterites (§18). The k softened to g is written k.
    #[test]
    fn irregular_preterites() {
        assert_eq!(third("kimaka", "preterite").0, "kimakaj");
        assert_eq!(third("tapaka", "preterite").0, "tapakaj");
        assert_eq!(third("miki", "preterite"), ("mikij".into(), "mikikej".into()));
        assert_eq!(third("kikaki", "preterite").0, "kikakij");
        assert_eq!(third("kalaki", "preterite").0, "kalaj");
        assert_eq!(third("kichiua", "preterite"), ("kichij".into(), "kichijkej".into()));
        assert_eq!(third("nejnemi", "preterite"), ("nejnen".into(), "nejnenkej".into()));
        assert_eq!(forms("kichiua", "preterite", 0).0, "nikchij");
        assert_eq!(forms("kikaki", "present", 2).0, "tijkaki");
        // nimikika «casi me muero».
        assert_eq!(forms("miki", "transitory", 0).0, "nimikika");
    }

    /// Directional, imperative and desiderative (§11–12).
    #[test]
    fn moods_and_directions() {
        assert_eq!(third("kita", "going"), ("kitati".into(), "kitatij".into()));
        assert_eq!(third("kita", "coming"), ("kitaki".into(), "kitakij".into()));
        assert_eq!(third("maltia", "came_back").0, "maltikoya");
        assert_eq!(forms("kita", "imperative", 2), ("xikita".into(), Some("xikitakan".into())));
        assert_eq!(forms("kita", "imperative", 3).0, "ma kita");
        assert_eq!(forms("kita", "imperative", 0), ("ma nikita".into(), Some("ma tikitakan".into())));
        assert_eq!(forms("motalia", "imperative", 2).0, "ximotali");
        assert_eq!(forms("temoua", "imperative", 2).0, "xitemo");
        assert_eq!(third("kita", "desiderative").0, "kitasneki");
        assert_eq!(third("kimati", "desiderative").0, "kimatisneki");
        assert_eq!(third("kilpia", "desiderative").0, "kilpijneki");
        assert_eq!(third("tâjtoua", "desiderative").0, "tâjtojneki");
        assert_eq!(third("takua", "desiderative").0, "takuajneki");
    }

    #[test]
    fn negation() {
        assert_eq!(forms("kita", "neg-preterite", 0).0, "anikitaj");
        assert_eq!(third("kipia", "neg-present").0, "akipia");
        assert_eq!(third("tâjtoua", "neg-preterite").0, "atâjtoj");
        assert_eq!(third("asi", "neg-present").0, "ayaj asi");
        assert_eq!(forms("kita", "neg-imperative", 2).0, "amo xikita");
        assert_eq!(forms("kita", "neg-imperative", 3).0, "ma amo kita");
    }

    #[test]
    fn typed_in_other_spellings() {
        let c = mecayapan();
        assert_eq!(c.conjugate("tâjtohua").unwrap().root, "tâjtoua");
        let r = c.conjugate("quita").unwrap();
        assert_eq!(r.root, "kita");
        assert!(r.known);
        assert_eq!(r.meaning.as_deref(), Some("verlo"));
        // Transitive verbs are cited with ta-: taita «ver».
        assert_eq!(c.conjugate("taita").unwrap().tables[0].rows[0].singular, "nitaita");
        // A ta- verb typed with ki-: «comerlo».
        let r = c.conjugate("kikua").unwrap();
        assert_eq!(r.tables[0].rows[0].singular, "nijkua");
        assert_eq!(r.tables[0].rows[0].es_singular.as_deref(), Some("yo lo como"));
        // Unknown verbs get their class from the ending.
        assert_eq!(third("tekiti", "future").0, "tekitis");
        assert_eq!(third("kuajkuauia", "future").0, "kuajkuauij");
    }
}
