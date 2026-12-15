//! Reporters: how `breakdance check` and `breakdance ir check` present their findings.
//!
//! A command turns its findings into one [`Report`] of tool-neutral [`Issue`]s and hands it to the
//! [`Reporters`] that the user selected with `--reporter <name>[:<path>]`. The console and json
//! reporters also read the command's own findings through [`Native`], so their output stays
//! exactly what it was before reporters existed.

pub mod console;
pub mod github;
pub mod json;
pub mod root;
pub mod sarif;

pub use root::SourceRoot;

#[cfg(test)]
#[path = "mod.test.rs"]
mod tests;

use crate::check::report::Finding as LeakFinding;
use crate::ir::repo_files::RepoFiles;
use crate::ir::rule::{Finding as IrFinding, Origin, Severity};
use crate::ir::taxonomy::Facts;
use anyhow::{Context, Result, bail};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::PathBuf,
};

/// How serious an issue is, in the words every reporter shares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The finding fails the run.
    Error,
    /// The finding is reported for a person to judge.
    Warning,
    /// The finding is informational only.
    Note,
}

impl Level {
    /// The lower-case word SARIF uses for the level.
    pub fn as_str(self) -> String {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Note => "note",
        }
        .to_string()
    }
}

/// One finding in the tool-neutral shape that every reporter understands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// Stable identifier of the rule that produced the finding.
    pub rule: String,
    /// How serious the finding is.
    pub level: Level,
    /// The human-readable explanation.
    pub message: String,
    /// The symbol the finding is about.
    pub symbol: String,
    /// The source file, when the finding has one.
    pub file: Option<String>,
    /// The line in `file`, when it is known.
    pub line: Option<i64>,
    /// The snapshot `file` and `line` belong to, when the finding says so.
    pub side: Option<Origin>,
    /// The structured description of the change, when the finding has one.
    pub facts: Option<Facts>,
}

/// What one command found, in the shared shape and in the command's own shape.
#[derive(Debug)]
pub struct Report {
    /// Every finding, in the shared shape.
    pub issues: Vec<Issue>,
    /// The command's own findings, for the reporters that print them unchanged.
    pub native: Native,
}

/// A command's own findings, as its text and json output has always rendered them.
#[derive(Debug)]
pub enum Native {
    /// `breakdance check`: each snapshot with its findings, including snapshots without any.
    Check(Vec<(String, Vec<LeakFinding>)>),
    /// `breakdance ir check`: the breaking-change findings, in the order the rules found them.
    Ir(Vec<IrFinding>),
}

impl Report {
    /// The report of `breakdance check`, built from the findings of each snapshot.
    pub fn check(results: Vec<(String, Vec<LeakFinding>)>) -> Self {
        let issues = results
            .iter()
            .flat_map(|(_, findings)| findings.iter().map(Issue::from))
            .collect();
        Self {
            issues,
            native: Native::Check(results),
        }
    }

    /// The report of `breakdance ir check`, built from its findings.
    pub fn ir(findings: Vec<IrFinding>) -> Self {
        let issues = findings.iter().map(Issue::from).collect();
        Self {
            issues,
            native: Native::Ir(findings),
        }
    }
}

impl Report {
    /// The same report with `root` in front of every file it names, in the shared issues and in
    /// the command's own findings alike.
    pub fn rooted(self, root: &SourceRoot) -> Self {
        let issues = self
            .issues
            .into_iter()
            .map(|issue| Issue {
                file: root.join_opt(issue.file),
                ..issue
            })
            .collect();
        let native = match self.native {
            Native::Check(results) => Native::Check(
                results
                    .into_iter()
                    .map(|(snapshot, findings)| {
                        let findings = findings
                            .into_iter()
                            .map(|finding| LeakFinding {
                                file: root.join_opt(finding.file),
                                ..finding
                            })
                            .collect();
                        (snapshot, findings)
                    })
                    .collect(),
            ),
            Native::Ir(findings) => Native::Ir(
                findings
                    .into_iter()
                    .map(|finding| IrFinding {
                        file: root.join_opt(finding.file),
                        ..finding
                    })
                    .collect(),
            ),
        };
        Self { issues, native }
    }
}

impl Report {
    /// The same report with the issues placed where a pull request can show them. Annotations
    /// attach only to files of the head commit and to its lines, so an issue located in the base
    /// snapshot keeps its file only when `head` lists it, and never its line. The command's own
    /// findings, which the console and json reporters print, stay as they are.
    pub fn annotatable(self, head: Option<&RepoFiles>) -> Self {
        let issues = self
            .issues
            .into_iter()
            .map(|issue| match issue.side {
                Some(Origin::Base) => {
                    let file = issue
                        .file
                        .filter(|file| head.is_some_and(|head| head.contains(file)));
                    Issue {
                        file,
                        line: None,
                        ..issue
                    }
                }
                _ => issue,
            })
            .collect();
        Self { issues, ..self }
    }
}

impl From<&LeakFinding> for Issue {
    /// A leak is an error: the policy the check ran does not allow the exposed type.
    fn from(finding: &LeakFinding) -> Self {
        let path = finding.path.join(" -> ");
        let hint = finding
            .hint
            .as_ref()
            .map(|hint| format!("; allow it with: {hint}"))
            .unwrap_or_default();
        Self {
            rule: finding.rule.clone(),
            level: Level::Error,
            message: format!("{} Path: {path}{hint}", finding.facts.sentence()),
            symbol: finding.symbol.clone(),
            file: finding.file.clone(),
            line: finding.line.map(i64::from),
            side: None,
            facts: Some(finding.facts.clone()),
        }
    }
}

impl From<&IrFinding> for Issue {
    /// A breaking finding is an error; a review finding is a warning for a person to judge.
    fn from(finding: &IrFinding) -> Self {
        let level = match finding.severity {
            Severity::Breaking => Level::Error,
            Severity::Review => Level::Warning,
        };
        Self {
            rule: finding.rule.to_string(),
            level,
            message: finding.message.clone(),
            symbol: finding.symbol.clone(),
            file: finding.file.clone(),
            line: finding.line,
            side: finding.side,
            facts: Some(finding.facts.clone()),
        }
    }
}

/// Renders a report to one output.
pub trait Reporter {
    /// Writes the whole report to `out`.
    fn render(&self, report: &Report, out: &mut dyn Write) -> Result<()>;
}

/// The reporters that `--reporter` can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Human-readable lines, the output the commands always printed.
    Console,
    /// A SARIF 2.1.0 log file.
    Sarif,
    /// GitHub Actions workflow commands, shown as pull request annotations.
    Github,
    /// The findings as JSON.
    Json,
}

impl Kind {
    /// Reads a reporter name, failing with the list of valid names.
    pub fn parse(name: String) -> Result<Self> {
        match name.as_str() {
            "console" => Ok(Kind::Console),
            "sarif" => Ok(Kind::Sarif),
            "github" => Ok(Kind::Github),
            "json" => Ok(Kind::Json),
            other => {
                bail!("unknown reporter {other}; expected one of console, sarif, github, json")
            }
        }
    }

    /// The name the user types for the reporter.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Console => "console",
            Kind::Sarif => "sarif",
            Kind::Github => "github",
            Kind::Json => "json",
        }
    }

    /// Where the reporter writes when the user gives no path.
    pub fn default_destination(self) -> Destination {
        match self {
            Kind::Sarif => Destination::File(PathBuf::from(sarif::DEFAULT_FILE)),
            Kind::Console | Kind::Github | Kind::Json => Destination::Stdout,
        }
    }

    /// A renderer for the reporter.
    fn reporter(self) -> Box<dyn Reporter> {
        match self {
            Kind::Console => Box::new(console::Console),
            Kind::Sarif => Box::new(sarif::Sarif),
            Kind::Github => Box::new(github::Github),
            Kind::Json => Box::new(json::Json),
        }
    }
}

/// Where a reporter writes its output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    /// Standard output.
    Stdout,
    /// A file, created with its missing parent directories.
    File(PathBuf),
}

impl Destination {
    /// The name of the destination in messages.
    fn describe(&self) -> String {
        match self {
            Destination::Stdout => "stdout".to_string(),
            Destination::File(path) => path.display().to_string(),
        }
    }

    /// Renders the report with `reporter` into this destination.
    fn write(&self, reporter: &dyn Reporter, report: &Report) -> Result<()> {
        match self {
            Destination::Stdout => reporter.render(report, &mut io::stdout().lock()),
            Destination::File(path) => {
                if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
                    fs::create_dir_all(dir)
                        .with_context(|| format!("creating {}", dir.display()))?;
                }
                let file =
                    File::create(path).with_context(|| format!("creating {}", path.display()))?;
                reporter.render(report, &mut { file })
            }
        }
    }
}

/// One selected reporter and the destination it writes to.
struct Entry {
    kind: Kind,
    destination: Destination,
    reporter: Box<dyn Reporter>,
}

impl Entry {
    /// Reads one `name` or `name:<path>` item of a `--reporter` value.
    fn parse(spec: &str) -> Result<Self> {
        let (name, path) = match spec.split_once(':') {
            Some((name, path)) => (name, Some(path)),
            None => (spec, None),
        };
        let kind = Kind::parse(name.to_string())?;
        let destination = match path {
            None => kind.default_destination(),
            Some("") => bail!("{name} needs a path after the colon, such as {name}:<path>"),
            Some("-") => Destination::Stdout,
            Some(path) => Destination::File(PathBuf::from(path)),
        };
        Ok(Self {
            kind,
            destination,
            reporter: kind.reporter(),
        })
    }
}

/// The reporters a command runs, in the order the user listed them.
pub struct Reporters {
    entries: Vec<Entry>,
}

impl Reporters {
    /// Chooses the reporters from the deprecated `--format` and the repeatable `--reporter`
    /// values. With neither flag the console reporter runs alone.
    pub fn select(format: Option<&str>, specs: &[String]) -> Result<Self> {
        match (format, specs.is_empty()) {
            (Some(_), false) => {
                bail!("--format and --reporter cannot be combined; use --reporter only")
            }
            (Some("text"), true) | (None, true) => Self::parse(&["console".to_string()]),
            (Some("json"), true) => Self::parse(&["json".to_string()]),
            (Some(other), true) => bail!("unknown format {other}; expected text or json"),
            (None, false) => Self::parse(specs),
        }
    }

    /// Parses `--reporter` values. Each value may hold several comma-separated reporters.
    pub fn parse(specs: &[String]) -> Result<Self> {
        let entries = specs
            .iter()
            .flat_map(|spec| spec.split(','))
            .map(Entry::parse)
            .collect::<Result<Vec<_>>>()?;
        Self::validate(&entries)?;
        Ok(Self { entries })
    }

    /// Refuses clashing destinations: a reporter listed twice, two writers of one file, or more
    /// than one reporter on stdout. Only github may share stdout, and only with console.
    fn validate(entries: &[Entry]) -> Result<()> {
        for (index, entry) in entries.iter().enumerate() {
            let earlier = &entries[..index];
            if earlier
                .iter()
                .any(|other| other.kind == entry.kind && other.destination == entry.destination)
            {
                bail!(
                    "{} is listed twice for the same destination",
                    entry.kind.label()
                );
            }
            if entry.destination != Destination::Stdout
                && earlier
                    .iter()
                    .any(|other| other.destination == entry.destination)
            {
                bail!("two reporters write to {}", entry.destination.describe());
            }
        }
        let stdout: Vec<Kind> = entries
            .iter()
            .filter(|entry| entry.destination == Destination::Stdout)
            .map(|entry| entry.kind)
            .collect();
        let others: Vec<Kind> = stdout
            .iter()
            .copied()
            .filter(|kind| *kind != Kind::Github)
            .collect();
        if others.len() > 1 {
            let names: Vec<&str> = others.iter().map(|kind| kind.label()).collect();
            bail!(
                "only one reporter may write to stdout, but {} do; give the others a path",
                names.join(" and ")
            );
        }
        if stdout.contains(&Kind::Github) && others.iter().any(|kind| *kind != Kind::Console) {
            bail!("github may share stdout only with console; give the other reporters a path");
        }
        Ok(())
    }

    /// Renders the report with every selected reporter, each into its own destination.
    pub fn run(&self, report: &Report) -> Result<()> {
        self.entries
            .iter()
            .try_for_each(|entry| entry.destination.write(entry.reporter.as_ref(), report))
    }
}
