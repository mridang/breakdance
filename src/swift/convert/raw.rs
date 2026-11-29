//! Keeps what has no symbol of its own, as written, in the extension map of the snapshot.

use crate::model::Symbol;
use crate::swift::dump::Graph;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Keeps the raw records that have no symbol of their own.
///
/// Every relationship goes on its source symbol (`swift_relationships`). The graphs' `metadata`
/// and `module`, relationships whose source is not a live symbol, and the skipped synthesized
/// symbols go on the first symbol, since the model has no snapshot-level extension map.
pub(crate) fn keep(
    graphs: &[Graph],
    ids: &BTreeMap<String, String>,
    synth_usrs: &BTreeSet<String>,
    symbols: &mut BTreeMap<String, Symbol>,
) {
    let mut loose: Vec<Value> = vec![];
    let mut synthesized: Vec<Value> = vec![];
    let mut seen = BTreeSet::new();
    for g in graphs {
        for s in &g.symbols {
            if synth_usrs.contains(&s.identifier.precise) && seen.insert(s.raw.to_string()) {
                synthesized.push(s.raw.clone());
            }
        }
        for r in &g.relationships {
            if !seen.insert(r.raw.to_string()) {
                continue;
            }
            match ids.get(&r.source).and_then(|id| symbols.get_mut(id)) {
                Some(sym) => {
                    let list = sym
                        .ext
                        .entry("swift_relationships".into())
                        .or_insert_with(|| json!([]));
                    if let Some(a) = list.as_array_mut() {
                        a.push(r.raw.clone());
                    }
                }
                None => loose.push(r.raw.clone()),
            }
        }
    }
    let Some(first) = symbols.values_mut().next() else {
        return;
    };
    let heads: Vec<Value> = graphs.iter().map(|g| g.raw_head.clone()).collect();
    first.ext.insert("swift_graphs".into(), Value::Array(heads));
    if !loose.is_empty() {
        first
            .ext
            .insert("swift_relationships_unattached".into(), Value::Array(loose));
    }
    if !synthesized.is_empty() {
        first.ext.insert(
            "swift_synthesized_symbols".into(),
            Value::Array(synthesized),
        );
    }
}
