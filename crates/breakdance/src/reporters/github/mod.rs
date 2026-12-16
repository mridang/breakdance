//! The GitHub reporter: workflow commands that GitHub Actions turns into pull request annotations.

use super::{Issue, Level, Report, Reporter};
use anyhow::Result;
use std::{fmt, io::Write};

#[cfg(test)]
#[path = "mod.test.rs"]
mod tests;

/// Prints one `::error` or `::warning` workflow command per issue.
pub struct Github;

impl Reporter for Github {
    /// Writes one workflow command per line.
    fn render(&self, report: &Report, out: &mut dyn Write) -> Result<()> {
        let rendered: String = report
            .issues
            .iter()
            .filter(|issue| issue.file.is_some())
            .map(|issue| format!("{}\n", Annotation(issue)))
            .collect();
        out.write_all(rendered.as_bytes())?;
        Ok(())
    }
}

/// One issue as a workflow command: `::error file=…,line=…,title=…::message`.
struct Annotation<'a>(&'a Issue);

impl Annotation<'_> {
    /// Escapes a message or, with `property` set, a property value, as GitHub documents.
    fn escape(text: &str, property: bool) -> String {
        let escaped = text
            .replace('%', "%25")
            .replace('\r', "%0D")
            .replace('\n', "%0A");
        if property {
            escaped.replace(':', "%3A").replace(',', "%2C")
        } else {
            escaped
        }
    }
}

impl fmt::Display for Annotation<'_> {
    /// Formats the command. `file` and `line` are left out when the issue does not know them.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let issue = self.0;
        let command = match issue.level {
            Level::Error => "error",
            Level::Warning | Level::Note => "warning",
        };
        let title = issue.facts.as_ref().map_or_else(
            || issue.rule.clone(),
            |facts| format!("{} {}", facts.code.as_str(), facts.name),
        );
        let properties: Vec<String> = [
            issue
                .file
                .as_deref()
                .map(|file| format!("file={}", Annotation::escape(file, true))),
            issue
                .file
                .as_ref()
                .and(issue.line)
                .map(|line| format!("line={line}")),
            Some(format!("title={}", Annotation::escape(&title, true))),
        ]
        .into_iter()
        .flatten()
        .collect();
        write!(
            f,
            "::{command} {}::{}",
            properties.join(","),
            Annotation::escape(&issue.message, false)
        )
    }
}
