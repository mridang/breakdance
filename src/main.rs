mod adapters;
mod check;
mod ir;
mod languages;
mod model;
mod store;

use anyhow::{Context, Result, bail};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

const USAGE: &str = "usage:
  super-ast import <language> <input>... [--format json|html|xml] [-o out.json] [--db store.db]
    (an <input> may be a directory: every .html/.htm file below it is read;
     with --db the raw input and every fact are stored as a new revision, and without -o the
     revision id is printed instead of the snapshot)
  super-ast check [<snapshot.json>...] [--db store.db [--revision <id|latest>]]
      [--policy policy.toml] [--format text|json] [--all-reaching]
  super-ast verify <input>... <language> [--format json|html|xml] [--examples N]
  super-ast verify --db store.db [--revision <id|latest>] [--examples N]
    (re-reads the stored raw input and lists every JSON leaf or HTML text node that no stored
     row represents)
  super-ast ir import <language> <input>... [--format json|html|xml] --db <file.db>
    (writes the snapshot of the inputs into the normalised IR tables and prints its id)
  super-ast ir check <old.db>#<snapshot> <new.db>#<snapshot> --language <language> [--format text|json]
    (runs every rule registered for the language; exit 1 when a finding is breaking)
  super-ast ir rules --language <language>
    (lists the rules registered for the language)

exit codes (check, verify, ir check): 0 clean, 1 findings or unrepresented values, 2 usage or I/O error";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("import") => import(&args[1..]).map(|()| false),
        Some("check") => run_check(&args[1..]),
        Some("verify") => run_verify(&args[1..]),
        Some("ir") => ir::cli::run(&args[1..]),
        _ => Err(anyhow::anyhow!("{USAGE}")),
    };
    match result {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

/// Reads the inputs (files, or the HTML pages below a directory) and converts them.
fn convert(
    language: &str,
    inputs: &[String],
    format: Option<adapters::InputFormat>,
) -> Result<(model::Snapshot, adapters::InputFormat, Vec<store::RawInput>)> {
    let files = inputs
        .iter()
        .map(|p| expand(Path::new(p)))
        .collect::<Result<Vec<_>>>()?
        .concat();
    let raws = files
        .iter()
        .map(|p| {
            let bytes = fs::read(p).with_context(|| format!("reading {}", p.display()))?;
            Ok(store::RawInput {
                name: p.to_string_lossy().into_owned(),
                bytes,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let texts = raws
        .iter()
        .map(|r| std::str::from_utf8(&r.bytes).with_context(|| format!("{} is not UTF-8", r.name)))
        .collect::<Result<Vec<_>>>()?;
    let format = match format {
        Some(f) => f,
        None => {
            let mut detected = raws
                .iter()
                .zip(&texts)
                .map(|(r, t)| adapters::InputFormat::detect(Some(&r.name), t));
            let first = detected.next().context("no input files")?;
            if detected.any(|f| f != first) {
                bail!("inputs mix formats (json, html, xml); pass --format to force one");
            }
            first
        }
    };
    let snapshot = adapters::adapt_with(language, format, &texts)?;
    Ok((snapshot, format, raws))
}

fn import(args: &[String]) -> Result<()> {
    let mut positional = Vec::new();
    let mut out: Option<&String> = None;
    let mut db: Option<&String> = None;
    let mut format: Option<adapters::InputFormat> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" | "--output" => out = Some(it.next().context("-o needs a path")?),
            "--db" => db = Some(it.next().context("--db needs a path")?),
            "--format" => {
                let f = it.next().context("--format needs json, html or xml")?;
                format = Some(adapters::InputFormat::parse(f)?);
            }
            flag if flag.starts_with("--") => bail!("unknown option {flag}\n{USAGE}"),
            _ => positional.push(a.clone()),
        }
    }
    let Some((language, inputs)) = positional.split_first() else {
        bail!("{USAGE}");
    };
    if inputs.is_empty() {
        bail!("{USAGE}");
    }
    let (snapshot, format, raws) = convert(language, inputs, format)?;
    let mut revision = None;
    if let Some(db) = db {
        let mut s = store::Store::open(Path::new(db))?;
        revision = Some(s.put(&snapshot, format, &raws)?);
    }
    let json = serde_json::to_string_pretty(&snapshot)?;
    match (out, revision) {
        (Some(path), rev) => {
            fs::write(path, json).with_context(|| format!("writing {path}"))?;
            if let Some(r) = rev {
                println!("revision {r}");
            }
        }
        (None, Some(r)) => println!("revision {r}"),
        (None, None) => println!("{json}"),
    }
    Ok(())
}

/// A file stands for itself; a directory for the HTML pages below it, in path order.
fn expand(path: &Path) -> Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path.to_path_buf()]);
    }
    let mut found = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
            let p = entry?.path();
            if p.is_dir() {
                stack.push(p);
            } else if p
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"))
            {
                found.push(p);
            }
        }
    }
    if found.is_empty() {
        bail!("no .html or .htm files under {}", path.display());
    }
    found.sort();
    Ok(found)
}

/// Returns true when any snapshot has findings.
fn run_check(args: &[String]) -> Result<bool> {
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

/// Returns true when any JSON leaf or HTML text node has no stored representation.
fn run_verify(args: &[String]) -> Result<bool> {
    let mut positional = Vec::new();
    let mut db: Option<&String> = None;
    let mut revision: Option<&String> = None;
    let mut format: Option<adapters::InputFormat> = None;
    let mut examples = 10usize;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--db" => db = Some(it.next().context("--db needs a path")?),
            "--revision" => revision = Some(it.next().context("--revision needs an id or latest")?),
            "--format" => {
                let f = it.next().context("--format needs json, html or xml")?;
                format = Some(adapters::InputFormat::parse(f)?);
            }
            "--examples" => {
                examples = it
                    .next()
                    .context("--examples needs a number")?
                    .parse()
                    .context("--examples needs a number")?;
            }
            flag if flag.starts_with("--") => bail!("unknown option {flag}\n{USAGE}"),
            _ => positional.push(a.clone()),
        }
    }
    let report = match db {
        Some(db) => {
            if !positional.is_empty() {
                bail!("verify takes either --db or inputs, not both\n{USAGE}");
            }
            let store = store::Store::open(Path::new(db))?;
            let id = store.resolve(revision.map_or("latest", String::as_str))?;
            store::verify::audit(&store, id)?
        }
        None => {
            if revision.is_some() {
                bail!("--revision needs --db\n{USAGE}");
            }
            let Some((language, inputs)) = positional.split_last() else {
                bail!("{USAGE}");
            };
            if inputs.is_empty() {
                bail!("{USAGE}");
            }
            let (snapshot, format, raws) = convert(language, inputs, format)?;
            let mut store = store::Store::in_memory()?;
            let id = store.put(&snapshot, format, &raws)?;
            store::verify::audit(&store, id)?
        }
    };
    print!("{}", report.text(examples));
    Ok(!report.missing.is_empty())
}
