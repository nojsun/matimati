//! The circumflex of the Nahuatl spelling reform, shared by the variants
//! written in Tlajkuilolpamitl: a vowel that absorbs another when two
//! pieces of a word meet takes a circumflex (tla + ijtoa → tlâjtoa,
//! ni + ajsi → nâjsi), unless both vowels are the same (ki + ijtoa →
//! kijtoa, ni + itta → nitta).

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
/// ta + ijtoua → tâjtoua, ki + ijtoa → kijtoa.
pub fn absorb_weak(prefix: &str, verb: &str) -> String {
    let Some(rest) = verb.strip_prefix('i') else {
        return format!("{prefix}{verb}");
    };
    match prefix.chars().last() {
        Some(v) if is_vowel(v) && v != 'i' => {
            let mut p: Vec<char> = prefix.chars().collect();
            let last = p.len() - 1;
            p[last] = hat(v);
            format!("{}{rest}", p.into_iter().collect::<String>())
        }
        _ => format!("{prefix}{rest}"),
    }
}

/// A prefix ending in a vowel (ni-, ti-, xi-, mo-, no-, to-) before a word
/// that starts with a vowel: the prefix's vowel drops and the other one
/// takes the circumflex, unless they are the same: ni + ajsi → nâjsi,
/// mo + asi → mâsi, ni + itta → nitta.
pub fn join(prefix: &str, rest: &str) -> String {
    let (Some(p), Some(r)) = (prefix.chars().last(), rest.chars().next()) else {
        return format!("{prefix}{rest}");
    };
    if !(is_vowel(p) && is_vowel(r)) {
        return format!("{prefix}{rest}");
    }
    let head: String = prefix.chars().take(prefix.chars().count() - 1).collect();
    let tail: String = rest.chars().skip(1).collect();
    let r = if r == p { r } else { hat(r) };
    format!("{head}{r}{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        assert_eq!(absorb_weak("tla", "ijtoa"), "tlâjtoa");
        assert_eq!(absorb_weak("ki", "ijtoa"), "kijtoa");
        assert_eq!(absorb_weak("ła", "ijtoua"), "łâjtoua");
        assert_eq!(join("ni", "ajsi"), "nâjsi");
        assert_eq!(join("ni", "itta"), "nitta");
        assert_eq!(join("an", "asij"), "anasij");
        assert_eq!(join("ni", "kochi"), "nikochi");
    }
}
