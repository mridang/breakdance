use super::index::Index;
use super::leaf::{Leaf, walk_html, walk_json};
use super::report::{Missing, Report};
use crate::adapters::InputFormat;
use crate::store::Store;
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::collections::BTreeMap;

pub fn audit(store: &Store, revision: i64) -> Result<Report> {
    let rev = store.revision(revision)?;
    let index = Index::new(store.values(revision)?);
    let mut leaves: Vec<(String, Leaf)> = Vec::new();
    for input in &rev.inputs {
        let text = std::str::from_utf8(&input.bytes)
            .with_context(|| format!("{} is not UTF-8", input.name))?;
        match rev.format {
            InputFormat::Json => {
                let v: Value = serde_json::from_str(text)
                    .with_context(|| format!("{} is not JSON", input.name))?;
                walk_json(&v, String::new(), &mut leaves);
            }
            InputFormat::Html => walk_html(text, &mut leaves),
            InputFormat::Xml => {
                bail!("{} is XML; verify reads JSON and HTML only", input.name)
            }
        }
    }
    let mut by_path: BTreeMap<String, Missing> = BTreeMap::new();
    for (path, leaf) in &leaves {
        let entry = by_path.entry(path.clone()).or_insert_with(|| Missing {
            path: path.clone(),
            total: 0,
            missing: 0,
            example: String::new(),
        });
        entry.total += 1;
        if !index.has(leaf) {
            if entry.missing == 0 {
                entry.example = leaf.display();
            }
            entry.missing += 1;
        }
    }
    let mut missing: Vec<Missing> = by_path.into_values().filter(|m| m.missing > 0).collect();
    missing.sort_by(|a, b| b.missing.cmp(&a.missing).then(a.path.cmp(&b.path)));
    Ok(Report {
        revision,
        language: rev.language,
        format: rev.format,
        tool: rev.tool,
        sha256: rev.sha256,
        created_at: rev.created_at,
        examined: leaves.len(),
        missing,
    })
}
