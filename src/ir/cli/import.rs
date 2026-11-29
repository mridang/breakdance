use super::USAGE;
use crate::ir::load::load;
use crate::ir::migrate;
use crate::model::Snapshot;
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;

pub(super) fn import(args: &[String]) -> Result<()> {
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
