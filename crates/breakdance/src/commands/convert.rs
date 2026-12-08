use crate::adapters::JSON_LANGUAGES;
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
        .map(|p| expand(Path::new(p), language))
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
    let format = format.unwrap_or_else(|| detect(&texts));
    let snapshot = adapters::adapt_with(language, format, &texts)?;
    Ok((snapshot, format, raws))
}

/// The format of inputs read without a `--format`: JSON when an input is a JSON document, which
/// only the languages in `JSON_LANGUAGES` read, and HTML otherwise.
fn detect(texts: &[&str]) -> adapters::InputFormat {
    let json = texts.iter().any(|t| t.trim_start().starts_with('{'));
    if json {
        adapters::InputFormat::Json
    } else {
        adapters::InputFormat::Html
    }
}

/// The file extensions a directory input yields for a language: HTML for every language, and JSON
/// as well for the languages whose documentation tool writes it.
fn extensions(language: &str) -> &'static [&'static str] {
    if JSON_LANGUAGES.contains(&language) {
        &["html", "htm", "json"]
    } else {
        &["html", "htm"]
    }
}

pub fn expand(path: &Path, language: &str) -> Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path.to_path_buf()]);
    }
    let extensions = extensions(language);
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
                .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
            {
                found.push(p);
            }
        }
    }
    if found.is_empty() {
        bail!(
            "no {} files under {}",
            extensions.join(", "),
            path.display()
        );
    }
    found.sort();
    Ok(found)
}
