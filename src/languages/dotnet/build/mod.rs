//! Assembles the snapshot from the converted type nodes.

mod annotate;
mod delegate;
mod facts;
mod members;
mod scope;
mod types;

use crate::languages::dotnet::ctx::ctx::Ctx;
use crate::languages::dotnet::ext;
use crate::languages::dotnet::raw::node::Node;
use crate::model::*;
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};

/// Builds the snapshot from declarations read from JSON or HTML. `source` is the tool and the
/// format version; `html` marks every symbol with `ext.source`.
pub(crate) fn build(
    types: Vec<Node>,
    mut unresolved: Vec<Unresolved>,
    source: (&str, &str),
    html: bool,
) -> Result<Snapshot> {
    let package = types
        .iter()
        .find_map(|t| t.assemblies.first().cloned())
        .unwrap_or_default();

    let by_uid: BTreeMap<&str, &Node> = types.iter().map(|t| (t.uid.as_str(), t)).collect();
    let ctx = Ctx {
        assembly: &package,
        known: by_uid.keys().copied().collect(),
        kinds: types
            .iter()
            .map(|t| (t.uid.as_str(), t.kind.as_str()))
            .collect(),
    };

    let mut symbols: Vec<Symbol> = vec![];
    for t in &types {
        symbols.extend(types::type_entries(t, &ctx, &by_uid, &mut unresolved));
    }

    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    let mut seen = BTreeSet::new();
    let mut unique = Vec::with_capacity(symbols.len());
    for s in symbols {
        if seen.insert(s.id.clone()) {
            unique.push(s);
        } else {
            unresolved.push(Unresolved {
                symbol: Some(s.id.clone()),
                reason: "duplicate symbol id, later occurrence dropped".into(),
            });
        }
    }
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    if html {
        for s in &mut unique {
            ext::set(&mut s.ext, "source", "html");
        }
    }

    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "dotnet".into(),
        package,
        source: SourceInfo {
            tool: source.0.into(),
            tool_version: None,
            format_version: Some(source.1.into()),
        },
        symbols: unique,
        unresolved,
    })
}
