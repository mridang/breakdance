//! Rustdoc JSON conversion of adapt.

use crate::model::{SCHEMA_VERSION, Snapshot, SourceInfo};
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use super::*;

/// Convert rustdoc JSON (format_version 61) into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let root: Value = serde_json::from_str(input).context("rust: input is not valid JSON")?;
    let obj = root
        .as_object()
        .context("rust: top-level JSON value must be an object")?;
    let version = obj
        .get("format_version")
        .and_then(Value::as_u64)
        .context("rust: missing numeric `format_version` (supported: 61)")?;
    if version != SUPPORTED_FORMAT_VERSION {
        bail!(
            "rust: unsupported rustdoc JSON format_version {version}; only format_version \
             {SUPPORTED_FORMAT_VERSION} is supported"
        );
    }
    let root_id = obj
        .get("root")
        .and_then(Value::as_u64)
        .context("rust: missing `root`")?;
    let index = id_map(obj.get("index")).context("rust: missing or malformed `index`")?;
    let paths = id_map(obj.get("paths")).context("rust: missing or malformed `paths`")?;
    let mut crates = BTreeMap::new();
    if let Some(m) = obj.get("external_crates").and_then(Value::as_object) {
        for (k, v) in m {
            if let (Ok(id), Some(name)) = (k.parse::<u64>(), v["name"].as_str()) {
                crates.insert(id, name.to_string());
            }
        }
    }
    let root_item = index
        .get(&root_id)
        .copied()
        .context("rust: `root` is not present in `index`")?;
    let crate_name = root_item["name"]
        .as_str()
        .context("rust: root module has no name")?
        .to_string();

    let mut ctx = Ctx {
        index,
        paths,
        crates,
        crate_name: crate_name.clone(),
        reach: BTreeMap::new(),
        canon: BTreeMap::new(),
        private_parent: BTreeMap::new(),
        ext_reexports: vec![],
        emitted: RefCell::new(BTreeSet::new()),
        unresolved: RefCell::new(vec![]),
    };
    ctx.compute_reachability(root_id);

    let mut out = Out::default();
    ctx.emit_all(root_id, obj, &mut out);

    let mut symbols = out.finish(&ctx);
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    ctx.keep_snapshot_level(obj, &mut symbols);
    let mut unresolved = ctx.unresolved.into_inner();
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    unresolved.dedup_by(|a, b| a.symbol == b.symbol && a.reason == b.reason);
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "rust".into(),
        package: crate_name,
        source: SourceInfo {
            tool: "rustdoc-json".into(),
            tool_version: None,
            format_version: Some(version.to_string()),
        },
        symbols,
        unresolved,
    })
}
