use super::USAGE;
use super::convert::convert;
use crate::{adapters, store};
use anyhow::{Context, Result, bail};
use std::{fs, path::Path};

pub fn run_import(args: &[String]) -> Result<()> {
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
