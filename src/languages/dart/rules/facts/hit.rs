//! The finding a Dart rule reports before it is rendered, and the set of those findings.

use crate::ir::rule::{Finding, Rule, Severity, render};
use std::collections::BTreeSet;

/// One finding before it is rendered. `kind` fills `{kind}`, `detail` fills `{detail}`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hit {
    pub symbol: String,
    pub kind: String,
    pub detail: String,
    pub file: Option<String>,
    pub line: Option<i64>,
}

/// The hits one rule found: sorted and without duplicates.
pub struct Hits(BTreeSet<Hit>);

impl Hits {
    /// Collects the hits, sorted and without duplicates.
    pub fn new(hits: Vec<Hit>) -> Self {
        Hits(hits.into_iter().collect())
    }

    /// Renders every hit with the rule's message template as a breaking finding.
    pub fn into_findings(self, rule: &dyn Rule) -> Vec<Finding> {
        self.0
            .into_iter()
            .map(|h| Finding {
                rule: rule.id(),
                severity: Severity::Breaking,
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
