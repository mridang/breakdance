//! Text rendering of the findings of one snapshot.

use super::Finding;
use std::fmt::Write;

/// Renders the findings of one snapshot as plain text.
pub fn text(snapshot: &str, findings: &[Finding]) -> String {
    let mut out = String::new();
    if findings.is_empty() {
        let _ = writeln!(out, "{snapshot}: no findings");
        return out;
    }
    let _ = writeln!(out, "{snapshot}: {} finding(s)", findings.len());
    for f in findings {
        let _ = writeln!(out, "\n{}", f.rule);
        let _ = writeln!(out, "  public symbol: {}", f.symbol);
        if let Some(file) = &f.file {
            let line = f.line.map(|line| format!(":{line}")).unwrap_or_default();
            let _ = writeln!(out, "  declared at:   {file}{line}");
        }
        let _ = writeln!(out, "  exposed type:  {}", f.exposed);
        let _ = writeln!(out, "  origin:        {}", f.origin);
        let _ = writeln!(out, "  path:          {}", f.path.join(" -> "));
        if let Some(hint) = &f.hint {
            let _ = writeln!(out, "  allow it with: {hint}");
        }
    }
    out
}
