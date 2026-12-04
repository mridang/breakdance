//! Builds the finding a rule reports, filled from the subject symbol and the place it is read from.

use crate::ir::rule::{Finding, Rule, render};
use crate::ir::schema::SymbolRow;

/// A finding about `subject`, filled from its kind and name. `at` gives the file and line.
pub(crate) fn finding(
    rule: &dyn Rule,
    subject: &SymbolRow,
    at: &SymbolRow,
    extra: &[(&str, &str)],
) -> Finding {
    let kind = subject
        .kind
        .map(|k| k.as_str().to_string())
        .unwrap_or_else(|| subject.source_kind.clone());
    let mut vars: Vec<(&str, &str)> = vec![
        ("kind", kind.as_str()),
        ("symbol", subject.qualified_name.as_str()),
    ];
    vars.extend_from_slice(extra);
    Finding {
        rule: rule.id(),
        severity: rule.severity(),
        symbol: subject.qualified_name.clone(),
        file: at.file.clone(),
        line: at.line,
        message: render(rule.message(), &vars),
    }
}
