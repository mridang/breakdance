//! The SARIF reporter: a SARIF 2.1.0 log with one run, for GitHub code scanning and other tools.

use super::{Issue, Report, Reporter};
use crate::ir::taxonomy::Facts;
use anyhow::Result;
use serde::Serialize;
use std::{collections::BTreeSet, io::Write};

#[cfg(test)]
#[path = "mod.test.rs"]
mod tests;

/// The file a SARIF reporter writes when the user gives no path.
pub const DEFAULT_FILE: &str = "breakdance.sarif";

const SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";

/// Writes a SARIF 2.1.0 log of the report.
pub struct Sarif;

impl Reporter for Sarif {
    /// Writes the log as pretty-printed JSON, followed by a newline.
    fn render(&self, report: &Report, out: &mut dyn Write) -> Result<()> {
        let log = Log::new(report);
        out.write_all(format!("{}\n", serde_json::to_string_pretty(&log)?).as_bytes())?;
        Ok(())
    }
}

/// The root of a SARIF log.
#[derive(Serialize)]
struct Log<'a> {
    #[serde(rename = "$schema")]
    schema: &'static str,
    version: &'static str,
    runs: Vec<Run<'a>>,
}

impl<'a> Log<'a> {
    /// The log of one report: one run of `breakdance`.
    fn new(report: &'a Report) -> Self {
        Self {
            schema: SCHEMA,
            version: "2.1.0",
            runs: vec![Run::new(report)],
        }
    }
}

/// One analysis run: the tool and its results.
#[derive(Serialize)]
struct Run<'a> {
    tool: Tool<'a>,
    results: Vec<ResultEntry<'a>>,
}

impl<'a> Run<'a> {
    /// The run of one report, with each distinct rule listed once in the driver.
    fn new(report: &'a Report) -> Self {
        let ids: BTreeSet<&str> = report.issues.iter().map(|i| i.rule.as_str()).collect();
        Self {
            tool: Tool {
                driver: Driver {
                    name: "breakdance",
                    version: env!("CARGO_PKG_VERSION"),
                    rules: ids.into_iter().map(|id| RuleEntry { id }).collect(),
                },
            },
            results: report.issues.iter().map(ResultEntry::new).collect(),
        }
    }
}

/// The tool that produced the run.
#[derive(Serialize)]
struct Tool<'a> {
    driver: Driver<'a>,
}

/// The tool's name, version and the rules it reported.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Driver<'a> {
    name: &'static str,
    version: &'static str,
    rules: Vec<RuleEntry<'a>>,
}

/// One rule the run reported.
#[derive(Serialize)]
struct RuleEntry<'a> {
    id: &'a str,
}

/// One finding of the run.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResultEntry<'a> {
    rule_id: &'a str,
    level: &'static str,
    message: Text<'a>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    locations: Vec<Location<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    properties: Option<serde_json::Map<String, serde_json::Value>>,
}

impl<'a> ResultEntry<'a> {
    /// The result of one issue, with a location only when the issue has a file.
    fn new(issue: &'a Issue) -> Self {
        let locations = issue
            .file
            .as_deref()
            .map(|uri| Location::new(uri, issue.line))
            .into_iter()
            .collect();
        Self {
            rule_id: &issue.rule,
            level: issue.level.as_str(),
            message: Text {
                text: &issue.message,
            },
            locations,
            properties: issue.facts.as_ref().map(Facts::json),
        }
    }
}

/// A piece of human-readable text.
#[derive(Serialize)]
struct Text<'a> {
    text: &'a str,
}

/// Where a result is.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Location<'a> {
    physical_location: PhysicalLocation<'a>,
}

impl<'a> Location<'a> {
    /// A location in the file `uri`, at `line` when it is known.
    fn new(uri: &'a str, line: Option<i64>) -> Self {
        Self {
            physical_location: PhysicalLocation {
                artifact_location: ArtifactLocation { uri },
                region: line.map(|start_line| Region { start_line }),
            },
        }
    }
}

/// The file of a physical location.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PhysicalLocation<'a> {
    artifact_location: ArtifactLocation<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    region: Option<Region>,
}

/// The URI of the file.
#[derive(Serialize)]
struct ArtifactLocation<'a> {
    uri: &'a str,
}

/// The line of a physical location, counted from 1.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Region {
    start_line: i64,
}
