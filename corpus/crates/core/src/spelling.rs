//! One key for every usual spelling of a word, so that calli, kalli, kajli and
//! kali (Nahuatl), dzib, tz'ib and ts'íib (Maya), or cuïsí and kwɨtsí
//! (Wixárika), find each other.

/// A language of Corpus: how its words are compared, listed and searched.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Language {
    Nahuatl,
    /// Yucatec Maya.
    Maya,
    /// Wixárika, or Huichol.
    Wixarika,
}

impl Language {
    /// From the `code` of `language.json`.
    pub fn from_code(code: &str) -> Option<Language> {
        match code {
            "nah" => Some(Language::Nahuatl),
            "yua" => Some(Language::Maya),
            "hch" => Some(Language::Wixarika),
            _ => None,
        }
    }

    /// The word in plain letters, from any usual spelling.
    pub fn letters(self, word: &str) -> String {
        match self {
            Language::Nahuatl => letters(word),
            Language::Maya => maya_letters(word),
            Language::Wixarika => wixarika_letters(word),
        }
    }

    /// The search key: the letters without what changes from one spelling to the next.
    pub fn key(self, word: &str) -> String {
        match self {
            Language::Nahuatl => key(word),
            Language::Maya => maya_key(word),
            Language::Wixarika => wixarika_key(word),
        }
    }

    /// The letter a word is listed under: ch, tl or k' are letters of their own.
    /// Every Wixárika word that seems to begin with a vowel begins with a
    /// glottal stop: 'iku goes under i.
    pub fn initial(self, word: &str) -> String {
        let l = self.letters(word);
        let l = if self == Language::Wixarika { l.trim_start_matches('\'') } else { &l };
        let long: &[&str] = match self {
            Language::Nahuatl => &["ch", "tl", "ts"],
            Language::Maya => &["ch'", "ts'", "ch", "ts", "k'", "p'", "t'"],
            Language::Wixarika => &["kw", "ts"],
        };
        match long.iter().find(|x| l.starts_with(**x)) {
            Some(x) => x.to_string(),
            None => l.chars().next().map(String::from).unwrap_or_default(),
        }
    }

    /// What puts words in alphabetical order.
    pub fn order(self, word: &str) -> String {
        match self {
            Language::Nahuatl => letters(word),
            // k' goes after every k; the glottal stop between vowels doesn't count.
            Language::Maya => {
                let l: Vec<char> = maya_letters(word).chars().collect();
                let mut out = String::with_capacity(l.len());
                for (i, &c) in l.iter().enumerate() {
                    match c {
                        '\'' if i > 0 && "hskpt".contains(l[i - 1]) => out.push('~'),
                        '\'' => {}
                        c => out.push(c),
                    }
                }
                out
            }
            // ɨ goes after every i; the glottal stop doesn't count.
            Language::Wixarika => wixarika_letters(word).replace('\'', "").replace('ɨ', "i~"),
        }
    }
}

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
fn letters(word: &str) -> String {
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
fn key(word: &str) -> String {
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

/// The word in the letters of 1984, from any usual spelling, colonial ones
/// included (dz, tz, c, h, pp, th); without tones, in lower case.
fn maya_letters(word: &str) -> String {
    let s: Vec<char> = fold(word)
        .chars()
        .map(|c| if matches!(c, '’' | '‘' | 'ʼ' | 'ʔ' | '`' | '´') { '\'' } else { c })
        .filter(|c| c.is_alphabetic() || *c == ' ' || *c == '\'')
        .collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let next = s.get(i + 1);
        let (text, used) = match (s[i], next) {
            ('c', Some('h')) => ("ch", 2),
            ('d', Some('z')) => ("ts'", 2),
            ('t', Some('z')) => ("ts", 2),
            ('t', Some('h')) => ("t'", 2),
            ('p', Some('p')) => ("p'", 2),
            ('q', Some('u')) => ("k", 2),
            ('c' | 'q', _) => ("k", 1),
            ('z', _) => ("s", 1),
            ('h', _) => ("j", 1),
            // uay, uinic: the w of the colonial books.
            ('u', Some('a' | 'e' | 'i' | 'o')) if i == 0 || s[i - 1] == ' ' => ("w", 1),
            (c, _) => {
                out.push(c);
                i += 1;
                continue;
            }
        };
        out.push_str(text);
        i += used;
    }
    out
}

/// Without glottal marks, spaces or double letters: k'iin, kin and kiin are
/// the same key; the best match is told apart by [`Language::letters`].
fn maya_key(word: &str) -> String {
    let mut out = String::new();
    for c in maya_letters(word).chars().filter(|c| c.is_alphabetic()) {
        if out.chars().last() != Some(c) {
            out.push(c);
        }
    }
    out
}

/// The word in today's letters, from the ones linguists and teachers have used
/// for Wixárika (c, qu, cu, v, s for ts; ï, ü or + for ɨ); without accents, in
/// lower case.
fn wixarika_letters(word: &str) -> String {
    // Before folding, which would turn ï into i.
    let barred: String = word
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| if matches!(c, 'ï' | 'ḯ' | 'ü' | 'ǘ' | 'ʉ' | '+') { 'ɨ' } else { c })
        .collect();
    let s: Vec<char> = fold(&barred)
        .chars()
        .map(|c| if matches!(c, '’' | '‘' | 'ʼ' | 'ʔ' | '`' | '´') { '\'' } else { c })
        .filter(|c| c.is_alphabetic() || *c == ' ' || *c == '\'')
        .collect();
    let vowel = |c: Option<&char>| c.is_some_and(|c| "aeiɨu".contains(*c));
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let (text, used) = match (s[i], s.get(i + 1)) {
            ('c', Some('u')) if vowel(s.get(i + 2)) => ("kw", 2),
            ('q', Some('u')) => ("k", 2),
            ('c' | 'q', _) => ("k", 1),
            ('t', Some('s' | 'z')) => ("ts", 2),
            ('s' | 'z', _) => ("ts", 1),
            ('v', _) => ("w", 1),
            ('j', _) => ("h", 1),
            ('l', _) => ("r", 1),
            ('o', _) => ("u", 1),
            (c, _) => {
                out.push(c);
                i += 1;
                continue;
            }
        };
        out.push_str(text);
        i += used;
    }
    out
}

/// Without glottal stops, spaces or double vowels, and with i for ɨ, which few
/// keyboards have. Double consonants stay, since Wixárika has none: perro is
/// Spanish, not peru; the best match is told apart by [`Language::letters`].
fn wixarika_key(word: &str) -> String {
    let l: Vec<char> = wixarika_letters(word).chars().filter(|c| c.is_alphabetic()).collect();
    let mut out = String::new();
    for (i, &c) in l.iter().enumerate() {
        let c = match c {
            'ɨ' => 'i',
            // kuaxa and kwaxa.
            'u' if i > 0 && l[i - 1] == 'k' && l.get(i + 1).is_some_and(|n| "aeiɨ".contains(*n)) => 'w',
            c => c,
        };
        if !"aeiu".contains(c) || out.chars().last() != Some(c) {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn initial(word: &str) -> String {
        Language::Nahuatl.initial(word)
    }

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

    #[test]
    fn spellings_of_a_maya_word_share_a_key() {
        for group in [
            &["ts'íib", "dzib", "tz'ib", "ts’íib", "tsiib"][..],
            &["wíinik", "uinic", "winik"],
            &["k'iin", "kin", "K’iin", "k'in"],
            &["naj", "nah", "naaj"],
            &["ja'", "ha", "ja"],
            &["otoch", "otoch"],
            &["p'aak", "ppac", "paak"],
            &["t'aan", "than", "t'an"],
            &["ko'olel", "colel", "koolel"],
            &["jak' óol", "jak'óol", "hak ol"],
        ] {
            for w in group {
                assert_eq!(maya_key(w), maya_key(group[0]), "{w} and {}", group[0]);
            }
        }
        assert_ne!(maya_letters("k'aan"), maya_letters("ka'an"));
    }

    #[test]
    fn maya_glottalised_letters_are_letters() {
        for (word, letter) in [("k'iin", "k'"), ("ka'an", "k"), ("ch'íich'", "ch'"), ("che'", "ch"), ("dzib", "ts'"), ("Tsíimin", "ts"), ("a'al", "a")] {
            assert_eq!(Language::Maya.initial(word), letter, "{word}");
        }
        let mut words = ["k'aay", "ko'olel", "kay", "k'an", "láak'"];
        words.sort_by_key(|w| Language::Maya.order(w));
        assert_eq!(words, ["kay", "ko'olel", "k'aay", "k'an", "láak'"]);
    }

    #[test]
    fn spellings_of_a_wixarika_word_share_a_key() {
        for group in [
            &["tuutú", "tutú", "tuutu"][..],
            &["kwɨtsí", "cuïsí", "kuïtsí", "kw+tsi", "kwitsi", "Kwɨɨtsi"],
            &["kepai", "quepái", "que'pai"],
            &["'ɨrɨ", "'ïrḯ", "ɨrɨ", "+r+", "’ürü", "iri"],
            &["wixárika", "Viixáarica", "wixarika", "vixárica"],
            &["hikuri", "hícuri", "jikuri"],
            &["tsikɨri", "sicḯri"],
        ] {
            for w in group {
                assert_eq!(wixarika_key(w), wixarika_key(group[0]), "{w} and {}", group[0]);
            }
        }
        assert_ne!(wixarika_letters("'iku"), wixarika_letters("'ɨku"));
    }

    #[test]
    fn wixarika_words_are_listed_by_their_first_sound() {
        for (word, letter) in [("'iku", "i"), ("'ɨrɨ", "ɨ"), ("kwie", "kw"), ("cuié", "kw"), ("kutsi", "k"), ("tsɨkɨ", "ts"), ("sicḯri", "ts"), ("Tatewarí", "t")] {
            assert_eq!(Language::Wixarika.initial(word), letter, "{word}");
        }
        let mut words = ["kɨrapu", "'iku", "kiekari", "'ɨrɨ", "haa"];
        words.sort_by_key(|w| Language::Wixarika.order(w));
        assert_eq!(words, ["haa", "'iku", "'ɨrɨ", "kiekari", "kɨrapu"]);
    }
}
