//! The findings one rule reports about a symbol.

use crate::ir::rule::{Finding, Rule, render};
use crate::ir::schema::SymbolRow;

/// Builds the findings of one rule. The rule's id, severity and message go into every finding.
pub struct Report<'a> {
    rule: &'a dyn Rule,
}

impl<'a> Report<'a> {
    /// A report for the rule.
    pub fn of(rule: &'a dyn Rule) -> Self {
        Report { rule }
    }

    /// The finding for a symbol, with `{detail}` filled from the rule's own detail text.
    pub fn about(&self, symbol: &SymbolRow, detail: &str) -> Finding {
        let kind = symbol
            .kind
            .map(|k| k.as_str().to_string())
            .unwrap_or_else(|| symbol.source_kind.clone());
        Finding {
            rule: self.rule.id(),
            severity: self.rule.severity(),
            symbol: symbol.qualified_name.clone(),
            file: symbol.file.clone(),
            line: symbol.line,
            message: render(
                self.rule.message(),
                &[
                    ("kind", &kind),
                    ("symbol", &symbol.qualified_name),
                    ("detail", detail),
                ],
            ),
        }
    }
}
