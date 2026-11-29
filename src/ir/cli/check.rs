use super::USAGE;
use super::output::{finding_json, finding_text};
use super::rules::unknown_language;
use crate::ir::load::load;
use crate::ir::migrate;
use crate::ir::read;
use crate::ir::rule::{Severity, SnapshotPair};
use crate::ir::rules;
use crate::model::Snapshot;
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
    let mut format = "text";
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--language" => language = Some(it.next().context("--language needs a name")?),
            "--format" => format = it.next().context("--format needs text or json")?,
            flag if flag.starts_with("--") => bail!("unknown option {flag}\n{USAGE}"),
            _ => positional.push(a.clone()),
        }
    }
    let [old_ref, new_ref] = positional.as_slice() else {
        bail!("ir check needs <old.db>#<snapshot> <new.db>#<snapshot>\n{USAGE}");
    };
    let language =
        language.with_context(|| format!("ir check needs --language <lang>\n{USAGE}"))?;
    if !matches!(format, "text" | "json") {
        bail!("unknown format {format}; expected text or json");
    }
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

    if format == "json" {
        let items: Vec<_> = findings.iter().map(finding_json).collect();
        println!("{}", serde_json::to_string_pretty(&items)?);
    } else {
        for finding in &findings {
            println!("{}", finding_text(finding));
        }
    }
    Ok(findings.iter().any(|f| f.severity == Severity::Breaking))
}
