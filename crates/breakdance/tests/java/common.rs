//! Shared lookups for the Java parser tests.

use breakdance::model::*;

/// Returns the symbol with the given id, panicking when it is missing.
pub fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

/// The `html_omits` values a symbol carries, as strings.
pub fn omits(s: &Symbol) -> Vec<String> {
    s.ext["html_omits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}
