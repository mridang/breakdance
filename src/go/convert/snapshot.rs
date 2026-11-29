//! Assembles a whole snapshot from a dump, inferring the module path when the dump omits it.

use super::context::ConvertContext;
use super::module::infer_module;
use super::package::adapt_package;
use crate::go::dump::ExtractorDump;
use crate::model::*;
use std::collections::BTreeSet;

/// Converts an extractor dump into a snapshot, recording the tool name and any unresolved items.
pub fn snapshot_from_dump(
    dump: ExtractorDump,
    tool: &str,
    mut unresolved: Vec<Unresolved>,
) -> anyhow::Result<Snapshot> {
    let paths: Vec<&str> = dump
        .packages
        .iter()
        .map(|p| p.import_path.as_str())
        .collect();
    let module = if dump.module.is_empty() {
        let m = infer_module(&paths);
        if !m.is_empty() {
            unresolved.push(Unresolved {
                symbol: None,
                reason: format!("module path not in input; inferred `{m}` from import paths"),
            });
        }
        m
    } else {
        dump.module.clone()
    };
    let known: BTreeSet<String> = dump
        .packages
        .iter()
        .flat_map(|p| {
            p.types
                .iter()
                .map(move |t| format!("{}.{}", p.import_path, t.name))
        })
        .collect();
    let cx = ConvertContext {
        module: &module,
        known: &known,
        tparams: vec![],
    };
    let mut syms = Vec::new();
    for p in &dump.packages {
        adapt_package(&cx, &dump, p, &mut syms, &mut unresolved);
    }
    syms.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "go".into(),
        package: module,
        source: SourceInfo {
            tool: tool.into(),
            tool_version: None,
            format_version: None,
        },
        symbols: syms,
        unresolved,
    })
}
