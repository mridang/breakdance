//! Entry points that read TypeDoc input, JSON or HTML, into a TypeScript snapshot.

use super::html::adapt_html as read_html;
use super::json::*;
use crate::model::*;
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Convert TypeDoc JSON output into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let root: Value = serde_json::from_str(input).context("input is not valid JSON")?;
    if !root.is_object() {
        bail!("TypeDoc output must be a JSON object");
    }
    let version =
        st(&root, "schemaVersion").context("missing `schemaVersion`: not TypeDoc JSON")?;
    let major: u64 = version
        .split('.')
        .next()
        .and_then(|m| m.parse().ok())
        .with_context(|| format!("unparseable schemaVersion `{version}`"))?;
    if major != SUPPORTED_MAJOR {
        bail!("unsupported TypeDoc schemaVersion `{version}` (supported major: {SUPPORTED_MAJOR})");
    }
    let package = st(&root, "packageName")
        .or_else(|| st(&root, "name"))
        .unwrap_or("")
        .to_string();

    let mut cx = Ctx {
        package: package.clone(),
        refl: HashMap::new(),
        sig: HashMap::new(),
        nodes: HashMap::new(),
        used: HashSet::new(),
        paths: HashSet::new(),
        out: vec![],
        unresolved: vec![],
        cur: None,
        known_files: known_files(&root),
    };
    for c in list(&root, "children") {
        cx.index(c, None);
    }
    for c in list(&root, "children") {
        cx.emit(c, None, true, None);
    }
    cx.out.sort_by(|a, b| a.id.cmp(&b.id));
    if let (Some(first), Some(m)) = (cx.out.first_mut(), root.as_object()) {
        let rest: serde_json::Map<String, Value> = m
            .iter()
            .filter(|(k, _)| k.as_str() != "children")
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        first.ext.insert("typedoc_root".into(), Value::Object(rest));
    }
    cx.unresolved
        .sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "typescript".into(),
        package,
        source: SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: Some(version.to_string()),
        },
        symbols: cx.out,
        unresolved: cx.unresolved,
    })
}

/// Parses one or more TypeDoc HTML pages into a snapshot, failing when no declaration page is among them.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    read_html(pages)
}
