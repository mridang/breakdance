//! The console reporter: the human-readable output that the commands have always printed.

use super::{Native, Report, Reporter};
use crate::check::report::text;
use crate::ir::cli::output::finding_text;
use anyhow::Result;
use std::io::Write;

#[cfg(test)]
#[path = "mod.test.rs"]
mod tests;

/// Prints `breakdance check` as one block per snapshot, and `breakdance ir check` as one
/// tab-separated line per finding.
pub struct Console;

impl Reporter for Console {
    /// Writes the command's own text rendering of its findings.
    fn render(&self, report: &Report, out: &mut dyn Write) -> Result<()> {
        let rendered: String = match &report.native {
            Native::Check(results) => results
                .iter()
                .map(|(snapshot, findings)| text(snapshot, findings))
                .collect(),
            Native::Ir(findings) => findings
                .iter()
                .map(|finding| format!("{}\n", finding_text(finding)))
                .collect(),
        };
        out.write_all(rendered.as_bytes())?;
        Ok(())
    }
}
