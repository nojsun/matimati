use corpus_core::search::{page, Filters, Gloss, Index};
use wasm_bindgen::prelude::*;

/// The dictionary of one language, loaded from its `index.json`.
#[wasm_bindgen]
pub struct Dictionary(Index);

#[wasm_bindgen]
impl Dictionary {
    #[wasm_bindgen(constructor)]
    pub fn new(index_json: &str) -> Result<Dictionary, String> {
        Index::from_json(index_json).map(Dictionary).map_err(|e| e.to_string())
    }

    /// The list for `query`, best first. `list` says whose words it shows:
    /// "es" or "en" for Spanish or English words with their Nahuatl
    /// equivalents, anything else for Nahuatl words, found in any spelling or
    /// dialect and by their meaning. `filters` is JSON, see `Filters`.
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
