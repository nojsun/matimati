//! One key for every usual spelling of a Nahuatl word, so that calli, kalli,
//! kajli and kali, or cuahuitl, kwawitl and kuauitl, find each other.

/// Without accents, circumflexes or marks, in lower case; ñ becomes n.
/// Used for Spanish and English, and as the first step for Nahuatl.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        out.push(match c {
            'á' | 'à' | 'ä' | 'â' | 'ā' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'ē' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'ī' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'ō' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'ū' => 'u',
            'ñ' => 'n',
            'ç' => 's',
            '\u{300}'..='\u{36f}' => continue,
            c => c,
        });
    }
    out
}

/// The word in plain Tlajkuilolpamitl letters, from any usual spelling.
pub fn letters(word: &str) -> String {
    let s: Vec<char> = fold(word).chars().filter(|c| c.is_alphabetic() || *c == ' ' || *c == '\'').collect();
    let vowel = |c: Option<&char>| c.is_some_and(|c| "aeiou".contains(*c));
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let (c, next, after) = (s[i], s.get(i + 1), s.get(i + 2));
        let mut used = 1;
        match (c, next) {
            ('c', Some('h')) => {
                out.push_str("ch");
                used = 2;
            }
            ('t', Some('z')) => {
                out.push_str("ts");
                used = 2;
            }
            ('q', Some('u')) => {
                // que, qui; but qua, quauh- (old spellings) are kua.
                out.push('k');
                used = if matches!(after, Some('e' | 'i')) { 2 } else { 1 };
            }
            ('c', Some('e' | 'i')) => out.push('s'),
            ('c' | 'q', _) => out.push('k'),
            ('z', _) => out.push('s'),
            // hu before a vowel and uh after one: the sound of w.
            ('h', Some('u')) if vowel(after) => {
                out.push('u');
                used = 2;
            }
            ('u', Some('h')) if !vowel(after) || i + 2 >= s.len() => {
                out.push('u');
                used = 2;
            }
            ('w' | 'v', _) => out.push('u'),
            ('h', _) => out.push('j'),
            ('ł', _) => out.push_str("tl"),
            ('\'', _) => {}
            _ => out.push(c),
        }
        i += used;
    }
    out
}

/// The search key: [`letters`] without what changes from one spelling or
/// dialect to the next (the saltillo, double letters, iya/ia, oua/oa).
pub fn key(word: &str) -> String {
    let mut out: Vec<char> = Vec::new();
    let l: Vec<char> = letters(word).chars().filter(|c| *c != 'j').collect();
    for (i, &c) in l.iter().enumerate() {
        let (prev, next) = (out.last().copied(), l.get(i + 1).copied());
        let silent = prev == Some(c)
            || (c == 'y' && prev == Some('i') && next.is_some_and(|n| "aeo".contains(n)))
            || (c == 'u' && prev == Some('o') && next == Some('a'));
        if !silent {
            out.push(c);
        }
    }
    out.into_iter().collect()
}

/// The letter a word is listed under: ch, tl and ts are letters of their own.
pub fn initial(word: &str) -> String {
    let l = letters(word);
    for two in ["ch", "tl", "ts"] {
        if l.starts_with(two) {
            return two.into();
        }
    }
    l.chars().next().map(String::from).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spellings_of_a_word_share_a_key() {
        for group in [
            &["kalli", "calli", "kali", "KALLI", "kālli"][..],
            &["kuauitl", "cuahuitl", "kwawitl", "quahuitl", "kuahuitl"],
            &["siuatl", "cihuatl", "siwatl", "zihuatl", "zivatl"],
            &["tlâjkuiloa", "tlahcuiloa", "tlajkuiloua", "tlacuiloa", "tlajkwilowa"],
            &["neuktli", "neuctli", "newktli"],
            &["metstli", "metztli", "mētztli"],
            &["tekitl", "tequitl"],
            &["tlapia", "tlapiya", "łapia"],
            &["ejekatl", "ehecatl", "ehēcatl", "e'ekatl"],
            &["nokniu", "nocniuh", "nokniw"],
            &["ueuetl", "huehuetl", "wewetl"],
        ] {
            for w in group {
                assert_eq!(key(w), key(group[0]), "{w} and {}", group[0]);
            }
        }
        // kajli keeps its l: calli and kajli meet through the double l.
        assert_eq!(key("kajli"), key("kalli"));
        assert_ne!(key("kalli"), key("kualli"));
    }

    #[test]
    fn digraphs_are_letters() {
        assert_eq!(initial("tlakua"), "tl");
        assert_eq!(initial("tzotzopaztli"), "ts");
        assert_eq!(initial("cualli"), "k");
        assert_eq!(initial("huipilli"), "u");
        assert_eq!(initial("Chalchiuitl"), "ch");
    }
}
