//! The fixed part of a rule: its id, severity, category and message template.

use crate::ir::rule::{Category, Severity};

/// What every finding of one rule shares: its id, severity, category and message template.
pub(crate) struct RuleSpec {
    /// Stable identifier, upper snake case.
    pub(crate) id: &'static str,
    /// How serious the rule's findings are.
    pub(crate) severity: Severity,
    /// The generic category of the rule's findings.
    pub(crate) category: Category,
    /// The message template, with `{kind}`, `{symbol}` and `{detail}` placeholders.
    pub(crate) message: &'static str,
}
