//! The json reporter: the JSON shapes that `--format json` has always printed, for each command.

use super::{Native, Report, Reporter};
use crate::check::report::json;
use crate::ir::cli::output::finding_json;
use anyhow::Result;
use std::io::Write;

#[cfg(test)]
#[path = "mod.test.rs"]
mod tests;

/// Prints `breakdance check` as one array of tagged findings, and `breakdance ir check` as one
/// array of findings, both pretty-printed.
pub struct Json;

impl Reporter for Json {
    /// Writes the command's own JSON rendering of its findings, followed by a newline.
    fn render(&self, report: &Report, out: &mut dyn Write) -> Result<()> {
        let rendered = match &report.native {
            Native::Check(results) => json(results),
            Native::Ir(findings) => {
                let items: Vec<_> = findings.iter().map(finding_json).collect();
                serde_json::to_string_pretty(&items)?
            }
        };
        out.write_all(format!("{rendered}\n").as_bytes())?;
        Ok(())
    }
}
