//! The pipeline that builds one snapshot from the decoded graphs of a package.

use super::{ids, live, parents, raw, relations, symbols};
use crate::languages::swift::dump::Graph;
use crate::model::{SCHEMA_VERSION, Snapshot, SourceInfo, Unresolved};
use anyhow::Result;
use std::collections::BTreeSet;

/// Builds the snapshot of a package from its graphs, the module graph first.
///
/// Symbols are deduplicated by USR across graphs, and synthesized symbols are skipped with one
/// unresolved entry that counts them. The result is sorted so that the same input always gives
/// the same snapshot.
pub(crate) fn build(graphs: &[Graph]) -> Result<Snapshot> {
    let package = graphs[0].module.name.clone();
    let own: BTreeSet<String> = graphs.iter().map(|g| g.module.name.clone()).collect();
    let (format_version, generator) = header(graphs);
    let mut live = live::collect(graphs);
    live::attach_outer_tparams(graphs, &mut live.by_usr);
    let mut unresolved = Vec::new();
    if live.synthesized > 0 {
        unresolved.push(Unresolved {
            symbol: None,
            reason: format!(
                "skipped {} synthesized symbols (::SYNTHESIZED:: USRs)",
                live.synthesized
            ),
        });
    }
    let links = parents::links(graphs, &live);
    let ids = ids::assign(&live, &links.parent_usr);
    let mut symbols = symbols::build_all(&live, &links, &ids, &own, &mut unresolved);
    relations::attach(graphs, &live, &ids, &own, &mut symbols, &mut unresolved);
    raw::keep(graphs, &ids, &live.synth_usrs, &mut symbols);
    for s in symbols.values_mut() {
        s.supertypes
            .sort_by(|a, b| (&a.relation, &a.ty.text).cmp(&(&b.relation, &b.ty.text)));
        s.supertypes
            .dedup_by(|a, b| a.relation == b.relation && a.ty.text == b.ty.text);
    }
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    unresolved.dedup_by(|a, b| a.symbol == b.symbol && a.reason == b.reason);
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "swift".into(),
        package,
        source: SourceInfo {
            tool: "swift-symbolgraph-extract".into(),
            tool_version: generator,
            format_version,
        },
        symbols: symbols.into_values().collect(),
        unresolved,
    })
}

/// The first format version and the first generator any graph reports.
fn header(graphs: &[Graph]) -> (Option<String>, Option<String>) {
    let (mut format_version, mut generator) = (None, None);
    for g in graphs {
        if let Some(m) = &g.metadata {
            if format_version.is_none() {
                format_version = m
                    .format_version
                    .as_ref()
                    .map(|v| format!("{}.{}.{}", v.major, v.minor, v.patch));
            }
            if generator.is_none() {
                generator = m.generator.clone();
            }
        }
    }
    (format_version, generator)
}
