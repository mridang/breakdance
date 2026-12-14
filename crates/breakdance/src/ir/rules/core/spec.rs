//! The fixed part of a rule: its id, severity, category and message template.

use crate::ir::rule::{Category, Severity};
use crate::ir::taxonomy::Code;

/// What every finding of one rule shares: its id, severity, category and message template.
pub(crate) struct RuleSpec {
    /// Stable identifier, upper snake case.
    pub(crate) id: &'static str,
    /// How serious the rule's findings are.
    pub(crate) severity: Severity,
    /// The generic category of the rule's findings.
    pub(crate) category: Category,
    /// Every change code the rule can report. A rule with one code gives it to each hit; a rule
    /// with several has each hit choose.
    pub(crate) codes: &'static [Code],
    /// The message template, with `{kind}`, `{symbol}` and `{detail}` placeholders.
    pub(crate) message: &'static str,
}
