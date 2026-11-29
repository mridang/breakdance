use super::USAGE;
use super::convert::convert;
use crate::{adapters, store};
use anyhow::{Context, Result, bail};
use std::path::Path;

pub fn run_verify(args: &[String]) -> Result<bool> {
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
