use corpus_core::{
    search::{page, Filters, Gloss, Index},
    spelling::Language,
};
use wasm_bindgen::prelude::*;

/// The dictionary of one language, loaded from its `index.json`.
#[wasm_bindgen]
pub struct Dictionary(Index);

#[wasm_bindgen]
impl Dictionary {
    /// `code` is the one in `language.json`: "nah", "yua".
    #[wasm_bindgen(constructor)]
    pub fn new(index_json: &str, code: &str) -> Result<Dictionary, String> {
        let language = Language::from_code(code).ok_or_else(|| format!("unknown language: {code}"))?;
        Index::from_json(language, index_json).map(Dictionary).map_err(|e| e.to_string())
    }

    /// The list for `query`, best first. `list` says whose words it shows:
    /// "es" or "en" for Spanish or English words with their
    /// equivalents, anything else for the words of the language, found in any
    /// spelling or dialect and by their meaning. `filters` is JSON, see `Filters`.
    /// Returns `{"total": n, "items": [...]}` as JSON.
    pub fn search(&self, list: &str, query: &str, filters: &str, offset: usize, limit: usize) -> Result<String, String> {
        let filters: Filters = serde_json::from_str(filters).map_err(|e| e.to_string())?;
        let gloss = match list {
            "es" => Some(Gloss::Es),
            "en" => Some(Gloss::En),
            _ => None,
        };
        match gloss {
            Some(gloss) => serde_json::to_string(&page(self.0.meanings(gloss, query, &filters), offset, limit)),
            None => serde_json::to_string(&page(self.0.search(query, &filters), offset, limit)),
        }
        .map_err(|e| e.to_string())
    }
}
