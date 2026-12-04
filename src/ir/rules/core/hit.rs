//! One hit a comparison rule finds: the symbol it is about, what changed, and where it is declared.

use super::spec::RuleSpec;
use super::symbol::Symbol;
use crate::ir::rule::{Finding, render};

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

    /// Turns the hit into a finding of the rule that declares `spec`, filling the message template
    /// with the hit's values.
    pub(crate) fn into_finding(self, spec: &RuleSpec) -> Finding {
        Finding {
            rule: spec.id,
            severity: spec.severity,
            message: render(
                spec.message,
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
