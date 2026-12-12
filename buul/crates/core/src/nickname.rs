//! Nickname rules: 2–20 characters of letters (any alphabet), numbers, spaces, `_ - .`, and no
//! offensive words in English or Spanish, even disguised ("f.u.c.k", "fuuuck", "sh1t").
//! firestore.rules repeats a simpler check as a safety net.

use unicode_normalization::UnicodeNormalization;

pub const NICKNAME_MIN: usize = 2;
pub const NICKNAME_MAX: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NicknameProblem {
    Length,
    Characters,
    Offensive,
}

impl NicknameProblem {
    pub fn id(self) -> &'static str {
        match self {
            NicknameProblem::Length => "length",
            NicknameProblem::Characters => "characters",
            NicknameProblem::Offensive => "offensive",
        }
    }
}

/// Words blocked anywhere inside a nickname, even when glued to other letters.
const BLOCKED_ANYWHERE: &[&str] = &[
    // English
    "fuck", "shit", "bitch", "cunt", "asshole", "bastard", "whore", "slut", "faggot", "nigger",
    "nigga", "retard", "rapist", "pussy", "penis", "vagina", "porn", "dildo", "wank", "jizz",
    "hitler", "kike", "tranny", "motherf", "blowjob", "handjob", "boner", "twat", "prick",
    // Spanish
    "puta", "puto", "pendej", "mierd", "cabron", "verga", "chinga", "cojon", "maric", "gilipolla",
    "malparid", "hijueput", "hijodeput", "culiao", "culero", "pinche", "panocha", "follar",
    "mamaguevo", "mamahuevo", "sudaca", "negrata", "concha",
];

/// Short words blocked only on their own, since they appear inside harmless words
/// (peacock, cucumber, Sussex, title, pijama, conocer...).
const BLOCKED_WORDS: &[&str] = &[
    "ass", "dick", "cock", "cum", "anal", "sex", "tit", "tits", "boob", "boobs", "fag", "nazi",
    "rape", "coon", "spic", "chink", "dyke", "hoe", "culo", "cono", "zorra", "perra", "polla",
    "pija", "joto", "mamon", "teta", "tetas", "pene",
];

/// Letters and digits people swap in to sneak words past filters.
fn lookalike(c: char) -> char {
    match c {
        '0' => 'o',
        '1' | '!' => 'i',
        '3' => 'e',
        '4' | '@' => 'a',
        '5' | '$' => 's',
        '7' => 't',
        '8' => 'b',
        c => c,
    }
}

/// Words split at capitals ("BigDick" -> "big dick"), lower case, no accents, look-alikes replaced.
fn normalize(text: &str) -> String {
    let mut split = String::new();
    let mut prev_lower = false;
    for c in text.chars() {
        if prev_lower && c.is_uppercase() {
            split.push(' ');
        }
        prev_lower = c.is_lowercase();
        split.push(c);
    }
    split
        .to_lowercase()
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(lookalike)
        .collect()
}

/// A word as runs of the same letter: "boob" → [(b,1), (o,2), (b,1)].
fn runs(text: &str) -> Vec<(char, usize)> {
    let mut out: Vec<(char, usize)> = Vec::new();
    for c in text.chars() {
        match out.last_mut() {
            Some((last, n)) if *last == c => *n += 1,
            _ => out.push((c, 1)),
        }
    }
    out
}

/// Each letter of the blocked word may repeat ("fuuuck"), without letting "boob" match "bob".
fn matches_at(text: &[(char, usize)], word: &[(char, usize)]) -> bool {
    text.len() >= word.len() && text.iter().zip(word).all(|((c, n), (w, need))| c == w && n >= need)
}

fn contains_word(text: &str, word: &str) -> bool {
    let (text, word) = (runs(text), runs(word));
    (0..text.len()).any(|i| matches_at(&text[i..], &word))
}

fn is_word(text: &str, word: &str) -> bool {
    let (text, word) = (runs(text), runs(word));
    text.len() == word.len() && matches_at(&text, &word)
}

pub fn is_offensive(nickname: &str) -> bool {
    let text = normalize(nickname);
    // Letters only, so spaced or dotted spellings ("f u c k", "s.h.i.t") are caught too.
    let letters: String = text.chars().filter(|c| c.is_ascii_lowercase()).collect();
    if BLOCKED_ANYWHERE.iter().any(|w| contains_word(&letters, w)) {
        return true;
    }
    text.split(|c: char| !c.is_ascii_lowercase())
        .filter(|w| !w.is_empty())
        .any(|word| BLOCKED_WORDS.iter().any(|b| is_word(word, b)))
}

pub fn nickname_problem(nickname: &str) -> Option<NicknameProblem> {
    let name = nickname.trim();
    let len = name.chars().count();
    if !(NICKNAME_MIN..=NICKNAME_MAX).contains(&len) {
        return Some(NicknameProblem::Length);
    }
    let allowed = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '-' | ' ');
    if !name.chars().all(allowed) || name.contains("  ") {
        return Some(NicknameProblem::Characters);
    }
    if is_offensive(name) {
        return Some(NicknameProblem::Offensive);
    }
    None
}

/// Maya-inspired suggestions for players who don't know what to pick.
const SUGGESTIONS: &[&str] = &[
    "Jaguar", "Quetzal", "Ceiba", "Cacao", "Kukulkan", "Ixchel", "Itzamna", "Balam", "Maize", "Obsidian", "Jade", "Chaak",
];

pub fn suggest_nickname(random: &mut impl FnMut() -> f64) -> String {
    let name = SUGGESTIONS[((random() * SUGGESTIONS.len() as f64) as usize).min(SUGGESTIONS.len() - 1)];
    format!("{name}{}", 10 + (random() * 990.0) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problems() {
        assert_eq!(nickname_problem("J"), Some(NicknameProblem::Length));
        assert_eq!(nickname_problem("Jaguar 22"), None);
        assert_eq!(nickname_problem("Ixchel_ñandú"), None);
        assert_eq!(nickname_problem("a  b"), Some(NicknameProblem::Characters));
        assert_eq!(nickname_problem("hi<3"), Some(NicknameProblem::Characters));
    }

    #[test]
    fn offensive_words_even_disguised() {
        for bad in ["fuuuck", "f.u.c.k", "Sh1t", "BigDick", "pendejo", "MIERDA", "cabrón", "ass"] {
            assert!(is_offensive(bad), "{bad}");
        }
        for ok in ["peacock", "cucumber", "Sussex", "title", "pijama", "conocer", "bob", "Cassandra"] {
            assert!(!is_offensive(ok), "{ok}");
        }
    }

    #[test]
    fn suggestions_are_valid() {
        let mut x = 0.0;
        let mut random = || {
            x = (x + 0.37) % 1.0;
            x
        };
        for _ in 0..20 {
            assert_eq!(nickname_problem(&suggest_nickname(&mut random)), None);
        }
    }
}
