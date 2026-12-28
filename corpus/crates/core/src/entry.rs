//! One word of the dictionary, as stored in `data/<language>/entries/*.jsonl`.

use serde::{Deserialize, Serialize};

/// A text in Spanish and, once translated, in English.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub es: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

/// The word in one dialect.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Form {
    /// In the spelling of the dictionary (Tlâjkuilolpamitl for Nahuatl).
    pub f: String,
    /// Dialect, one of the `variants` of `language.json`.
    pub v: String,
    /// Where it comes from, one of `sources.json`.
    #[serde(rename = "ref")]
    pub source: String,
    /// As the source spells it.
    #[serde(default, rename = "as")]
    pub spelled: Vec<String>,
    /// The source gives it with an owner («his face»).
    #[serde(default)]
    pub poss: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Example {
    /// In the language of the dictionary.
    #[serde(alias = "nah")]
    pub text: String,
    pub es: String,
    pub en: String,
    #[serde(rename = "ref")]
    pub source: String,
    /// The work the source quotes, with its own abbreviation.
    #[serde(default)]
    pub cite: Option<String>,
}

/// An article of a dictionary that may only be copied unaltered, word for word:
/// `*bold*` and `_italics_` as printed, subentries after « ¶ ».
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quote {
    pub text: String,
    #[serde(rename = "ref")]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Its address: `/corpus/<language>/<id>/`.
    pub id: String,
    /// The headword: the most common form.
    pub word: String,
    /// Tells apart different words that are written the same.
    #[serde(default)]
    pub n: Option<u32>,
    pub pos: Vec<String>,
    pub senses: Vec<Text>,
    pub forms: Vec<Form>,
    #[serde(default)]
    pub examples: Vec<Example>,
    #[serde(default)]
    pub quotes: Vec<Quote>,
    /// Ids of other words: with the same meaning in Nahuatl, of the same family in Maya.
    #[serde(default)]
    pub see: Vec<String>,
    /// Andrews-Campbell-Karttunen spelling, without vowel length.
    #[serde(default)]
    pub ack: Option<String>,
    /// INALI spelling (2014).
    #[serde(default)]
    pub inali: Option<String>,
    /// The verb of the conjugator this one is, where it is cited in another form.
    #[serde(default)]
    pub conj: Option<String>,
    /// How it is used.
    #[serde(default, rename = "use")]
    pub usage: Option<Text>,
}

impl Entry {
    pub fn has_pos(&self, pos: &str) -> bool {
        self.pos.iter().any(|p| p == pos)
    }

    pub fn is_verb(&self) -> bool {
        ["v", "vi", "vt", "vr", "va", "vm", "vp"].iter().any(|p| self.has_pos(p))
    }

    /// Its dialects, without repeats, in the order of the forms.
    pub fn variants(&self) -> Vec<&str> {
        unique(self.forms.iter().map(|f| f.v.as_str()))
    }

    /// The sources that have it, without repeats.
    pub fn sources(&self) -> Vec<&str> {
        unique(self.forms.iter().map(|f| f.source.as_str()))
    }
}

fn unique<'a>(all: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut out = Vec::new();
    for x in all {
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

/// Reads the entries of one `.jsonl` file.
pub fn parse(jsonl: &str) -> Result<Vec<Entry>, String> {
    jsonl
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| serde_json::from_str(l).map_err(|e| format!("line {}: {e}", i + 1)))
        .collect()
}
