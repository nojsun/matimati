//! The circumflex of the Nahuatl spelling reform, shared by the variants
//! written in Tlajkuilolpamitl: a vowel that absorbs another when two
//! pieces of a word meet takes a circumflex (tla + ijtoa → tlâjtoa,
//! ni + ajsi → nâjsi), also when both vowels are the same (ki + ijtoa →
//! kîjtoa, ni + itta → nîtta). No vowel is ever written twice.

fn is_vowel(c: char) -> bool {
    "aeio".contains(c)
}

/// The vowel with a circumflex.
pub fn hat(c: char) -> char {
    match c {
        'a' => 'â',
        'e' => 'ê',
        'i' => 'î',
        'o' => 'ô',
        c => c,
    }
}

/// A prefix ending in a vowel before a verb whose weak i it absorbs:
/// ta + ijtoua → tâjtoua, ki + ijtoa → kîjtoa.
pub fn absorb_weak(prefix: &str, verb: &str) -> String {
    match (verb.strip_prefix('i'), prefix.chars().last()) {
        (Some(rest), Some(v)) if is_vowel(v) => {
            let head = &prefix[..prefix.len() - 1];
            format!("{head}{}{rest}", hat(v))
        }
        _ => format!("{prefix}{verb}"),
    }
}

/// A prefix ending in a vowel (ni-, ti-, xi-, mo-, no-, to-) before a word
/// that starts with a vowel: the prefix's vowel drops and the other one
/// takes the circumflex: ni + ajsi → nâjsi, mo + asi → mâsi,
/// ni + itta → nîtta.
pub fn join(prefix: &str, rest: &str) -> String {
    match (prefix.chars().last(), rest.chars().next()) {
        (Some(p), Some(r)) if is_vowel(p) && is_vowel(r) => {
            let head = &prefix[..prefix.len() - 1];
            format!("{head}{}{}", hat(r), &rest[1..])
        }
        _ => format!("{prefix}{rest}"),
    }
}

/// A prefix that keeps its vowel before a different one (tla + ita →
/// tlaita, o + ajsik → oajsik) but fuses with an equal one: tla + ana →
/// tlâna, ki + ita → kîta, o + olin → ôlin.
pub fn join_equal(prefix: &str, rest: &str) -> String {
    if prefix.chars().last() == rest.chars().next() {
        join(prefix, rest)
    } else {
        format!("{prefix}{rest}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        assert_eq!(absorb_weak("tla", "ijtoa"), "tlâjtoa");
        assert_eq!(absorb_weak("ki", "ijtoa"), "kîjtoa");
        assert_eq!(absorb_weak("ła", "ijtoua"), "łâjtoua");
        assert_eq!(join("ni", "ajsi"), "nâjsi");
        assert_eq!(join("ni", "itta"), "nîtta");
        assert_eq!(join("an", "asij"), "anasij");
        assert_eq!(join("ni", "kochi"), "nikochi");
        assert_eq!(join_equal("tla", "ana"), "tlâna");
        assert_eq!(join_equal("tla", "ita"), "tlaita");
        assert_eq!(join_equal("ki", "ita"), "kîta");
        assert_eq!(join_equal("o", "ajsik"), "oajsik");
    }

    /// In every Nahuatl variant, no form repeats a vowel, whatever the verb
    /// starts with and whatever prefix it takes.
    #[test]
    fn no_vowel_is_written_twice() {
        use crate::conjugate::{Options, Result};
        fn check(name: &str, r: Result) {
            for table in &r.tables {
                for row in &table.rows {
                    for form in [Some(&row.singular), row.plural.as_ref()].into_iter().flatten() {
                        let plain = form.replace('â', "a").replace('ê', "e").replace('î', "i").replace('ô', "o");
                        let twice = ["aa", "ee", "ii", "oo"].iter().any(|v| plain.contains(v));
                        assert!(!twice, "{name}, {}: {form}", table.id);
                    }
                }
            }
        }
        macro_rules! variant {
            ($module:ident, $file:literal, $kinds:expr) => {
                let raw: serde_json::Value =
                    serde_json::from_str(include_str!(concat!("../../../data/languages/", $file))).unwrap();
                let c: crate::$module::Conjugation = serde_json::from_value(raw["conjugation"].clone()).unwrap();
                for e in &c.lexicon {
                    check($file, c.conjugate(&e.entry).unwrap());
                }
                for verb in ["ana", "eua", "itta", "ijkuiloa", "olini", "kochi"] {
                    for kind in $kinds {
                        let opts = Options { kind: Some(kind.into()), ..Default::default() };
                        check($file, c.conjugate_with(verb, &opts).unwrap());
                    }
                }
            };
        }
        variant!(nahuatl, "nahuatl.json", ["none", "ki", "tla", "te", "mo"]);
        variant!(guerrero, "guerrero.json", ["none", "ki", "tla", "mo"]);
        variant!(mecayapan, "mecayapan.json", ["none", "ki", "ta", "mo"]);
        variant!(bajio, "bajio.json", ["none", "ki", "mo"]);
    }
}
