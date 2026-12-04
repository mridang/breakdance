//! Constant values from `constant-values.html` and the literal spelling the JSON dump uses.

use super::text::sel;
use crate::base::html::{Source, has_class};
use scraper::{ElementRef, Html};
use std::collections::BTreeMap;

/// Constant values from `constant-values.html`: the id (`pkg.Type.NAME`) to the declared type
/// and the value as written.
pub(crate) fn constants(doc: &Html, out: &mut BTreeMap<String, (String, String)>) {
    for table in doc.select(&sel("div.summary-table")) {
        let cells: Vec<ElementRef> = table
            .children()
            .filter_map(ElementRef::wrap)
            .filter(|c| !has_class(c, "table-header"))
            .collect();
        for row in cells.chunks(3) {
            let [first, _, last] = row else {
                continue;
            };
            let Some(code) = first.select(&sel("code[id]")).next() else {
                continue;
            };
            let id = code.value().attr("id").unwrap_or_default().to_string();
            let ty = Source::Text
                .read(*first)
                .split(' ')
                .next_back()
                .unwrap_or_default()
                .to_string();
            out.insert(id, (ty, Source::Text.read(*last)));
        }
    }
}

/// The constant as the JSON dump spells it (`String.valueOf`), undoing the source literal.
pub(crate) fn constant_literal(ty: &str, raw: &str) -> String {
    match ty {
        "String" if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') => raw
            [1..raw.len() - 1]
            .replace("\\n", "\n")
            .replace("\\t", "\t")
            .replace("\\\"", "\"")
            .replace("\\\\", "\\"),
        "long" => raw.strip_suffix(['L', 'l']).unwrap_or(raw).to_string(),
        "float" => raw.strip_suffix(['f', 'F']).unwrap_or(raw).to_string(),
        "char" if raw.len() == 3 && raw.starts_with('\'') && raw.ends_with('\'') => {
            raw[1..2].to_string()
        }
        _ => raw.to_string(),
    }
}
