//! One breaking-change hit: the symbol that changed, what changed, and where it is declared.

use super::symbol::Symbol;
use crate::ir::rule::{Finding, Rule, render};

/// A symbol a comparison rule reports, with the detail that the finding's message shows.
pub(crate) struct Hit {
    symbol: String,
    kind: String,
    detail: String,
    file: Option<String>,
    line: Option<i64>,
}

impl Hit {
    /// A hit about `symbol`, located where the symbol is declared.
    pub(crate) fn about(symbol: &Symbol, detail: String) -> Hit {
        let (file, line) = symbol.location();
        Hit {
            symbol: symbol.qualified().to_string(),
            kind: symbol.display_kind(),
            detail,
            file,
            line,
        }
    }

    /// Turns the hit into a finding of `rule`, filling the rule's message with the hit's values.
    pub(crate) fn into_finding(self, rule: &dyn Rule) -> Finding {
        Finding {
            rule: rule.id(),
            severity: rule.severity(),
            message: render(
                rule.message(),
                &[
                    ("kind", &self.kind),
                    ("symbol", &self.symbol),
                    ("detail", &self.detail),
                ],
            ),
            symbol: self.symbol,
            file: self.file,
            line: self.line,
        }
    }
}
