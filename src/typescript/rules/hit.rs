//! What a search returns before it is rendered, and the rendering of hits into findings of one
//! rule.

use super::facts::display;
use super::member::Member;
use crate::ir::rule::{Finding, Rule, render};
use std::collections::HashSet;

/// One hit of a search: the path, the detail, and where to point.
pub(crate) struct Hit {
    pub(crate) kind: String,
    pub(crate) symbol: String,
    pub(crate) detail: String,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
}

/// Builds a hit that points at `member`, with the given detail text.
pub(crate) fn hit(member: &Member, detail: impl Into<String>) -> Hit {
    Hit {
        kind: member.kind_word(),
        symbol: display(&member.path),
        detail: detail.into(),
        file: member.row.file.clone(),
        line: member.row.line,
    }
}

/// Renders the hits as findings of one rule, dropping repeats of the same (symbol, detail).
pub(crate) fn findings(rule: &dyn Rule, hits: Vec<Hit>) -> Vec<Finding> {
    let mut seen = HashSet::new();
    hits.into_iter()
        .filter(|h| seen.insert((h.symbol.clone(), h.detail.clone())))
        .map(|h| Finding {
            rule: rule.id(),
            severity: rule.severity(),
            message: render(
                rule.message(),
                &[
                    ("kind", &h.kind),
                    ("symbol", &h.symbol),
                    ("detail", &h.detail),
                ],
            ),
            symbol: h.symbol,
            file: h.file,
            line: h.line,
        })
        .collect()
}
