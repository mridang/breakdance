//! Shared helpers that pair old and new symbols and build the hits the comparison rules report.

use super::side::Side;
use super::symbol::Symbol;

pub(crate) struct Hit {
    pub(crate) symbol: String,
    pub(crate) kind: String,
    pub(crate) detail: String,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
}

pub(crate) fn public_pairs<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Symbol, &'a Symbol)> {
    old.symbols
        .iter()
        .filter(|s| old.public.contains(&s.qualified) && new.public.contains(&s.qualified))
        .filter_map(|o| new.get(&o.qualified).map(|n| (o, n)))
        .collect()
}

pub(crate) fn hit(symbol: &Symbol, located: &Symbol, detail: String) -> Hit {
    Hit {
        symbol: symbol.qualified.clone(),
        kind: symbol
            .kind
            .clone()
            .unwrap_or_else(|| symbol.source_kind.clone()),
        detail,
        file: located.file.clone(),
        line: located.line,
    }
}

pub(crate) fn written(text: &Option<String>) -> &str {
    text.as_deref().unwrap_or("")
}
