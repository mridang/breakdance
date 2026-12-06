use super::USAGE;
use crate::check;
use crate::model;
use crate::reporters::{Report, Reporters, SourceRoot};
use crate::store;
use anyhow::{Context, Result, bail};
use std::{fs, path::Path};

pub fn run_check(args: &[String]) -> Result<bool> {
    let mut snapshots = Vec::new();
    let mut policy_path: Option<&String> = None;
    let mut db: Option<&String> = None;
    let mut revision: Option<&String> = None;
    let mut format: Option<&str> = None;
    let mut reporter_specs: Vec<String> = Vec::new();
    let mut all_reaching = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--policy" => policy_path = Some(it.next().context("--policy needs a path")?),
            "--db" => db = Some(it.next().context("--db needs a path")?),
            "--revision" => revision = Some(it.next().context("--revision needs an id or latest")?),
            "--format" => {
                format = Some(it.next().context("--format needs text or json")?.as_str());
            }
            "--reporter" => {
                reporter_specs.push(it.next().context("--reporter needs a name")?.clone());
            }
            "--source-root" => {
                it.next().context("--source-root needs a directory")?;
            }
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
    let reporters = Reporters::select(format, &reporter_specs)?;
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
    let failed = results.iter().any(|(_, f)| !f.is_empty());
    let root = SourceRoot::from_args(args);
    reporters.run(&Report::check(results).rooted(&root))?;
    Ok(failed)
}
