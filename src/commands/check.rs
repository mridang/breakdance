use super::USAGE;
use crate::check;
use crate::model;
use crate::store;
use anyhow::{Context, Result, bail};
use std::{fs, path::Path};

pub fn run_check(args: &[String]) -> Result<bool> {
    let mut snapshots = Vec::new();
    let mut policy_path: Option<&String> = None;
    let mut db: Option<&String> = None;
    let mut revision: Option<&String> = None;
    let mut format = "text";
    let mut all_reaching = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--policy" => policy_path = Some(it.next().context("--policy needs a path")?),
            "--db" => db = Some(it.next().context("--db needs a path")?),
            "--revision" => revision = Some(it.next().context("--revision needs an id or latest")?),
            "--format" => format = it.next().context("--format needs text or json")?,
            "--all-reaching" => all_reaching = true,
            flag if flag.starts_with("--") => bail!("unknown option {flag}\n{USAGE}"),
            _ => snapshots.push(a),
        }
    }
    if db.is_none() && revision.is_some() {
        bail!("--revision needs --db\n{USAGE}");
    }
    if snapshots.is_empty() && db.is_none() {
        bail!("{USAGE}");
    }
    if !matches!(format, "text" | "json") {
        bail!("unknown format {format}; expected text or json");
    }
    let policy = match policy_path {
        Some(p) => check::Policy::load(Path::new(p))?,
        None => check::Policy::default(),
    };
    let mut results = Vec::new();
    if let Some(db) = db {
        let store = store::Store::open(Path::new(db))?;
        let id = store.resolve(revision.map_or("latest", String::as_str))?;
        let snapshot = store.snapshot(id)?;
        let findings = check::check(&snapshot, &policy, all_reaching)?;
        results.push((format!("{db}#{id}"), findings));
    }
    for path in snapshots {
        let text = fs::read_to_string(path).with_context(|| format!("reading {path}"))?;
        let snapshot: model::Snapshot =
            serde_json::from_str(&text).with_context(|| format!("parsing snapshot {path}"))?;
        let findings = check::check(&snapshot, &policy, all_reaching)?;
        results.push((path.clone(), findings));
    }
    if format == "json" {
        println!("{}", check::report::json(&results));
    } else {
        for (path, findings) in &results {
            print!("{}", check::report::text(path, findings));
        }
    }
    Ok(results.iter().any(|(_, f)| !f.is_empty()))
}
