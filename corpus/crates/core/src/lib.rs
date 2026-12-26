//! Corpus: one entry per word, whatever its spelling or dialect.
//!
//! - [`entry`]: the format of `data/<language>/entries/*.jsonl`
//! - [`spelling`]: turns any usual spelling of Nahuatl into the same key
//! - [`search`]: the search that runs in the browser

pub mod entry;
pub mod search;
pub mod spelling;
