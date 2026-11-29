use crate::{adapters, model, store};
use anyhow::bail;
use anyhow::{Context, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn convert(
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

pub fn expand(path: &Path) -> Result<Vec<PathBuf>> {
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
