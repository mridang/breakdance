//! `super-ast ir`: import snapshots into IR databases, check two snapshots with the rules of their
//! language, and list those rules. `run` returns true when a breaking finding was reported (exit
//! 1); usage and I/O errors are `Err` (exit 2). Both sides of a check are read back from their
//! databases and loaded into one scratch database, so the rules always see one pair.

use crate::ir::load::load;
use crate::ir::migrate;
use crate::ir::read;
use crate::ir::rule::{Finding, Severity, SnapshotPair};
use crate::ir::rules;
use crate::model::Snapshot;
use anyhow::{Context, Result, bail};
use rusqlite::Connection;
use serde_json::json;
use std::fs;
use std::path::Path;

const USAGE: &str = "usage:
  super-ast ir import <language> <input>... [--format json|html|xml] --db <file.db>
    (reads the inputs as `import` does, or a single snapshot JSON as `import -o` writes it, and
     writes the snapshot into the IR tables of <file.db>; prints the snapshot id)
  super-ast ir check <old.db>#<snapshot> <new.db>#<snapshot> --language <language> [--format text|json]
    (runs every rule registered for the language and prints the findings;
     exit 1 when a finding is breaking)
  super-ast ir rules --language <language>
    (lists the rules registered for the language)";

/// Runs one `ir` subcommand. True when `check` found a breaking change.
pub fn run(args: &[String]) -> Result<bool> {
    match args.first().map(String::as_str) {
        Some("import") => import(&args[1..]).map(|()| false),
        Some("check") => check(&args[1..]),
        Some("rules") => rules_command(&args[1..]).map(|()| false),
        _ => bail!("{USAGE}"),
    }
}

fn import(args: &[String]) -> Result<()> {
    let mut positional = Vec::new();
    let mut db: Option<&String> = None;
    let mut format: Option<crate::adapters::InputFormat> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--db" => db = Some(it.next().context("--db needs a path")?),
            "--format" => {
                let f = it.next().context("--format needs json, html or xml")?;
                format = Some(crate::adapters::InputFormat::parse(f)?);
            }
            flag if flag.starts_with("--") => bail!("unknown option {flag}\n{USAGE}"),
            _ => positional.push(a.clone()),
        }
    }
    let db = db.with_context(|| format!("ir import needs --db <file.db>\n{USAGE}"))?;
    let Some((language, inputs)) = positional.split_first() else {
        bail!("{USAGE}");
    };
    if inputs.is_empty() {
        bail!("{USAGE}");
    }
    let snapshot = match snapshot_file(inputs)? {
        Some(snapshot) => snapshot,
        None => crate::convert(language, inputs, format)?.0,
    };
    if snapshot.language != language.as_str() {
        bail!(
            "the input is a {} snapshot, not {language}",
            snapshot.language
        );
    }
    let mut conn = migrate::open(Path::new(db))?;
    let id = load(&mut conn, &snapshot)?;
    println!("snapshot {id}");
    Ok(())
}

/// A single input that is already a snapshot (the JSON `import -o` writes) is read as it is.
/// Anything else goes through the adapters.
fn snapshot_file(inputs: &[String]) -> Result<Option<Snapshot>> {
    let [path] = inputs else {
        return Ok(None);
    };
    let Ok(text) = fs::read_to_string(path) else {
        return Ok(None);
    };
    Ok(serde_json::from_str::<Snapshot>(&text).ok())
}

/// Reads one `<db>#<snapshot>` reference back into a snapshot. The database must exist.
fn read_side(reference: &str) -> Result<Snapshot> {
    let (path, id) = reference
        .rsplit_once('#')
        .with_context(|| format!("{reference} is not <db>#<snapshot>"))?;
    let id: i64 = id
        .parse()
        .with_context(|| format!("snapshot id {id:?} in {reference} is not a number"))?;
    let conn = migrate::open_existing(Path::new(path))?;
    read::snapshot(&conn, id)
}

fn check(args: &[String]) -> Result<bool> {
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

fn rules_command(args: &[String]) -> Result<()> {
    let mut language: Option<&String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--language" => language = Some(it.next().context("--language needs a name")?),
            other => bail!("unknown argument {other}\n{USAGE}"),
        }
    }
    let language =
        language.with_context(|| format!("ir rules needs --language <lang>\n{USAGE}"))?;
    let rules = rules::for_language(language).with_context(|| unknown_language(language))?;
    for rule in &rules {
        println!(
            "{}\t{}\t{}",
            rule.id(),
            rule.severity().as_str(),
            rule.message()
        );
    }
    Ok(())
}

fn unknown_language(language: &str) -> String {
    let known: Vec<&str> = rules::languages().collect();
    format!("unknown language {language}; expected one of {known:?}")
}

/// One finding as a text line: severity, rule, `file:line` (or `-`), message.
fn finding_text(f: &Finding) -> String {
    let location = match (&f.file, f.line) {
        (Some(file), Some(line)) => format!("{file}:{line}"),
        (Some(file), None) => file.clone(),
        _ => "-".to_string(),
    };
    format!(
        "{}\t{}\t{}\t{}",
        f.severity.as_str(),
        f.rule,
        location,
        f.message
    )
}

fn finding_json(f: &Finding) -> serde_json::Value {
    json!({
        "rule": f.rule,
        "severity": f.severity.as_str(),
        "symbol": f.symbol,
        "file": f.file,
        "line": f.line,
        "message": f.message,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(file: Option<&str>, line: Option<i64>) -> Finding {
        Finding {
            rule: "OBJECT_REMOVED",
            severity: Severity::Breaking,
            symbol: "p.f".into(),
            file: file.map(str::to_string),
            line,
            message: "public Function p.f was removed".into(),
        }
    }

    #[test]
    fn a_text_line_names_the_location_or_a_dash() {
        assert_eq!(
            finding_text(&finding(Some("client.go"), Some(12))),
            "breaking\tOBJECT_REMOVED\tclient.go:12\tpublic Function p.f was removed"
        );
        assert_eq!(
            finding_text(&finding(None, None)),
            "breaking\tOBJECT_REMOVED\t-\tpublic Function p.f was removed"
        );
    }

    #[test]
    fn json_carries_every_documented_field() {
        let value = finding_json(&finding(Some("a.go"), None));
        for key in ["rule", "severity", "symbol", "file", "line", "message"] {
            assert!(value.get(key).is_some(), "missing {key}");
        }
        assert_eq!(value["severity"], "breaking");
        assert!(value["line"].is_null());
    }

    #[test]
    fn a_reference_without_a_hash_is_refused() {
        let err = read_side("store.db").unwrap_err().to_string();
        assert!(err.contains("is not <db>#<snapshot>"), "{err}");
    }

    #[test]
    fn an_unknown_language_lists_the_known_ones() {
        assert!(unknown_language("cobol").contains("expected one of"));
    }
}
