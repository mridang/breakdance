//! The entry point of the JSON reader: builds the snapshot of one dump.

use super::ctx::{Ctx, top_level_id};
use super::helpers::{Obj, objs, s};
use super::package::{package_symbol, referenced_libs};
use super::scope::mark_scoped_type_params;
use super::sections::{SECTIONS, top_level_sections};
use super::top_level::{top_level_accessors, top_level_functions, top_level_variables};
use crate::model::*;
use anyhow::{Result, bail};
use serde_json::Value;
use std::collections::BTreeMap;

/// Converts one analyzer dump into a snapshot. `tool` names the producer, and `extra` carries the
/// notes the reader has already made.
pub(crate) fn adapt_value(v: &Value, tool: &str, extra: Vec<Unresolved>) -> Result<Snapshot> {
    let Some(root) = v.as_object() else {
        bail!("dart JSON must be an object")
    };
    let Some(package) = s(root, "package") else {
        bail!("dart JSON has no `package`")
    };
    let entry = s(root, "entry").unwrap_or("");
    let lib = entry.strip_prefix("lib/").unwrap_or(entry);
    let prefix = format!("package:{package}/{lib}");
    let mut ctx = Ctx {
        names: BTreeMap::new(),
        prefix: prefix.clone(),
        package: package.to_string(),
        libs: referenced_libs(root),
    };
    register_names(root, &mut ctx);

    let mut out: Vec<Symbol> = vec![package_symbol(root, package, entry, &prefix)];
    let mut unresolved = extra;
    top_level_sections(root, &ctx, &mut out, &mut unresolved);
    top_level_functions(root, &ctx, &mut out, &mut unresolved);
    top_level_accessors(root, &ctx, &mut out, &mut unresolved);
    top_level_variables(root, &ctx, &mut out);

    mark_scoped_type_params(&mut out);
    out.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "dart".into(),
        package: package.into(),
        source: SourceInfo {
            tool: tool.into(),
            tool_version: None,
            format_version: None,
        },
        symbols: out,
        unresolved,
    })
}

/// Records the id of every top-level declaration by its name, so that a type reference to it
/// resolves to that declaration.
fn register_names(root: &Obj, ctx: &mut Ctx) {
    for sec in SECTIONS {
        for d in objs(root, sec) {
            if let Some(n) = s(d, "exportedAs").or(s(d, "name")) {
                let id = top_level_id(sec, d, n, ctx);
                ctx.names.entry(n.to_string()).or_insert(id);
            }
        }
    }
}
