//! What a rule's search returns before it is rendered, and the rendering of hits into findings.

use crate::ir::rule::{Finding, Rule, render};

/// One hit of a search: the kind word, the path a reader sees, the detail, and where to point.
pub(crate) struct Hit {
    pub(crate) kind: String,
    pub(crate) symbol: String,
    pub(crate) detail: String,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
}

/// The hits of one search, in the order they were found.
pub(crate) struct Hits(Vec<Hit>);

impl FromIterator<Hit> for Hits {
    fn from_iter<I: IntoIterator<Item = Hit>>(iter: I) -> Self {
        Hits(iter.into_iter().collect())
    }
}

impl Hits {
    /// Renders the hits as findings of one rule, dropping repeats of the same (symbol, detail).
    pub(crate) fn findings(self, rule: &dyn Rule) -> Vec<Finding> {
        let keys: Vec<(String, String)> = self
            .0
            .iter()
            .map(|h| (h.symbol.clone(), h.detail.clone()))
            .collect();
        self.0
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !keys[..*i].contains(&keys[*i]))
            .map(|(_, h)| Finding {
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
}
