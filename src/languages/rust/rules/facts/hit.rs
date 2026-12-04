//! One place a rule fired, before it becomes a finding.

use crate::ir::rule::{Finding, Rule, render};

use super::Symbol;

/// One place a rule fired. `symbol` is the qualified name the message names; `detail` is the
/// rule's own words for the change.
pub struct Hit {
    symbol: String,
    detail: String,
    file: Option<String>,
    line: Option<i64>,
}

impl Hit {
    /// A hit at the location of `located`, naming `symbol`, with the rule's detail.
    pub fn at(located: &Symbol, symbol: &str, detail: impl Into<String>) -> Self {
        Self {
            symbol: symbol.to_string(),
            detail: detail.into(),
            file: located.file().map(str::to_string),
            line: located.line(),
        }
    }

    /// The finding the rule reports for this hit, with its message filled in.
    pub fn finding(self, rule: &dyn Rule) -> Finding {
        let message = render(
            rule.message(),
            &[("symbol", &self.symbol), ("detail", &self.detail)],
        );
        Finding {
            rule: rule.id(),
            severity: rule.severity(),
            symbol: self.symbol,
            file: self.file,
            line: self.line,
            message,
        }
    }
}
