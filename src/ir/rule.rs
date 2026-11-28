//! The rule contract: a rule reads typed queries over the `ir_` tables for a pair of snapshots
//! and returns findings. A rule owns its message template; `render` fills its placeholders.

use anyhow::Result;
use rusqlite::Connection;

/// How serious a finding is. Only breaking findings fail a check; a review finding is reported
/// for a person to judge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Breaking,
    Review,
}

impl Severity {
    /// The word a report prints for the severity.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Breaking => "breaking",
            Severity::Review => "review",
        }
    }
}

/// The `ir_snapshot` ids of the old and the new side of a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotPair {
    pub old: i64,
    pub new: i64,
}

/// One thing a rule found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    /// Qualified name of the symbol the finding is about.
    pub symbol: String,
    pub file: Option<String>,
    pub line: Option<i64>,
    pub message: String,
}

pub trait Rule {
    /// Stable identifier, upper snake case.
    fn id(&self) -> &'static str;
    fn severity(&self) -> Severity;
    /// Message template; `{kind}` and `{symbol}` are the placeholders.
    fn message(&self) -> &'static str;
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>>;
}

/// Replaces `{name}` placeholders in a template. Unknown placeholders are left as written.
pub fn render(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (name, value) in vars {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_fills_known_placeholders_and_keeps_unknown_ones() {
        let text = render(
            "public {kind} {symbol} was removed {other}",
            &[("kind", "Function"), ("symbol", "p.f")],
        );
        assert_eq!(text, "public Function p.f was removed {other}");
    }
}
