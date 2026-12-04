//! A hit: what a rule found, before it becomes a finding, with the placeholder values of its
//! message.

use crate::ir::rule::{Finding, Rule, render};

/// What a rule found before it becomes a `Finding`: the symbol, its kind word, its location and
/// the extra placeholder values of the rule's message.
#[derive(Debug, Clone)]
pub(crate) struct Hit {
    /// Qualified name of the symbol.
    pub(crate) symbol: String,
    /// The kind word a message prints, such as `method`.
    pub(crate) kind: String,
    /// The source file of the symbol, when the snapshot has one.
    pub(crate) file: Option<String>,
    /// The source line of the symbol, when the snapshot has one.
    pub(crate) line: Option<i64>,
    /// Placeholder values of the message besides `{kind}` and `{symbol}`.
    pub(crate) extra: Vec<(&'static str, String)>,
}

impl Hit {
    /// Turns every hit into a finding of the rule.
    pub(crate) fn findings(hits: Vec<Hit>, rule: &dyn Rule) -> Vec<Finding> {
        hits.into_iter().map(|hit| hit.finding(rule)).collect()
    }

    /// Fills the rule's message template with the hit's values and builds the finding.
    fn finding(self, rule: &dyn Rule) -> Finding {
        let message = {
            let vars: Vec<(&str, &str)> = [
                ("kind", self.kind.as_str()),
                ("symbol", self.symbol.as_str()),
            ]
            .into_iter()
            .chain(self.extra.iter().map(|(key, value)| (*key, value.as_str())))
            .collect();
            render(rule.message(), &vars)
        };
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
