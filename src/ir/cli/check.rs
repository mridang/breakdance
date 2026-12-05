use super::USAGE;
use super::rules::unknown_language;
use crate::ir::load::load;
use crate::ir::migrate;
use crate::ir::read;
use crate::ir::rule::{Severity, SnapshotPair};
use crate::ir::rules;
use crate::model::Snapshot;
use crate::reporters::{Report, Reporters, SourceRoot};
use anyhow::{Context, Result, bail};
use rusqlite::Connection;
use std::path::Path;

/// Reads one `<db>#<snapshot>` reference back into a snapshot. The database must exist.
pub(super) fn read_side(reference: &str) -> Result<Snapshot> {
    let (path, id) = reference
        .rsplit_once('#')
        .with_context(|| format!("{reference} is not <db>#<snapshot>"))?;
    let id: i64 = id
        .parse()
        .with_context(|| format!("snapshot id {id:?} in {reference} is not a number"))?;
    let conn = migrate::open_existing(Path::new(path))?;
    read::snapshot(&conn, id)
}

pub(super) fn check(args: &[String]) -> Result<bool> {
    let mut positional = Vec::new();
    let mut language: Option<&String> = None;
    let mut format: Option<&str> = None;
    let mut reporter_specs: Vec<String> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--language" => language = Some(it.next().context("--language needs a name")?),
            "--format" => {
                format = Some(it.next().context("--format needs text or json")?.as_str());
            }
            "--reporter" => {
                reporter_specs.push(it.next().context("--reporter needs a name")?.clone());
            }
            "--source-root" => {
                it.next().context("--source-root needs a directory")?;
            }
            flag if flag.starts_with("--") => bail!("unknown option {flag}\n{USAGE}"),
            _ => positional.push(a.clone()),
        }
    }
    let [old_ref, new_ref] = positional.as_slice() else {
        bail!("ir check needs <old.db>#<snapshot> <new.db>#<snapshot>\n{USAGE}");
    };
    let language =
        language.with_context(|| format!("ir check needs --language <lang>\n{USAGE}"))?;
    let reporters = Reporters::select(format, &reporter_specs)?;
    let rules = rules::for_language(language).with_context(|| unknown_language(language))?;

    let old = read_side(old_ref)?;
    let new = read_side(new_ref)?;
    for (side, snapshot) in [(old_ref, &old), (new_ref, &new)] {
        if snapshot.language != language.as_str() {
            bail!(
                "{side} holds a {} snapshot, not {language}",
                snapshot.language
            );
        }
    }
    let mut scratch = Connection::open_in_memory()?;
    let pair = SnapshotPair {
        old: load(&mut scratch, &old)?,
        new: load(&mut scratch, &new)?,
    };
    let mut findings = Vec::new();
    for rule in &rules {
        findings.extend(rule.check(&scratch, pair)?);
    }
    let unexplained = rules::unexplained(language, &scratch, pair, &findings)?;
    findings.extend(unexplained);

    let breaking = findings.iter().any(|f| f.severity == Severity::Breaking);
    let root = SourceRoot::from_args(args);
    reporters.run(&Report::ir(findings).rooted(&root))?;
    Ok(breaking)
}
