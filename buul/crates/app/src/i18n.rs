//! English and Spanish text, kept in i18n/*.json and built into the WebAssembly. `{0}`,
//! `{1}` mark where values go. A few entries hold simple HTML (bold, links, paragraphs) and are
//! shown with `inner_html`; they are our own text, never a player's.

use leptos::prelude::*;
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Es];
    pub fn id(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
        }
    }
    pub fn from_id(id: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.id() == id)
    }
    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
        }
    }
}

fn strings(lang: Lang) -> &'static Value {
    static EN: OnceLock<Value> = OnceLock::new();
    static ES: OnceLock<Value> = OnceLock::new();
    match lang {
        Lang::En => EN.get_or_init(|| serde_json::from_str(include_str!("../i18n/en.json")).unwrap()),
        Lang::Es => ES.get_or_init(|| serde_json::from_str(include_str!("../i18n/es.json")).unwrap()),
    }
}

/// Looks up a dotted key ("status.pick"); a missing entry shows the key itself.
pub fn lookup(lang: Lang, key: &str) -> String {
    key.split('.')
        .try_fold(strings(lang), |v, k| v.get(k))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| key.to_string())
}

/// The language picked in Settings; reading text through it follows changes.
#[derive(Clone, Copy)]
pub struct I18n {
    pub lang: RwSignal<Lang>,
}

impl I18n {
    pub fn t(&self, key: &str) -> String {
        lookup(self.lang.get(), key)
    }
    /// Text with values put in place of `{0}`, `{1}`…
    pub fn f(&self, key: &str, args: &[&str]) -> String {
        let mut text = self.t(key);
        for (i, a) in args.iter().enumerate() {
            text = text.replace(&format!("{{{i}}}"), a);
        }
        text
    }
}

pub fn use_i18n() -> I18n {
    expect_context::<I18n>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_have_the_same_keys() {
        fn keys(v: &Value, prefix: &str, out: &mut Vec<String>) {
            match v {
                Value::Object(m) => m.iter().for_each(|(k, v)| keys(v, &format!("{prefix}.{k}"), out)),
                _ => out.push(prefix.to_string()),
            }
        }
        let (mut en, mut es) = (vec![], vec![]);
        keys(strings(Lang::En), "", &mut en);
        keys(strings(Lang::Es), "", &mut es);
        assert_eq!(en, es);
        assert_eq!(lookup(Lang::Es, "roll"), "Lanzar");
    }
}
