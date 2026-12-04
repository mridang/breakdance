//! Keeps what has no symbol of its own, as written, in the extension map of the snapshot.

use crate::languages::swift::dump::Graph;
use crate::languages::swift::ext;
use crate::model::Symbol;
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
    let mut loose = Vec::new();
    let mut synthesized = Vec::new();
    let mut seen = BTreeSet::new();
    for g in graphs {
        for s in &g.symbols {
            if synth_usrs.contains(&s.identifier.precise) {
                let record = ext::symbol(s);
                if seen.insert(record.to_string()) {
                    synthesized.push(record);
                }
            }
        }
        for r in &g.relationships {
            let record = ext::relation(r);
            if !seen.insert(record.to_string()) {
                continue;
            }
            match ids.get(&r.source).and_then(|id| symbols.get_mut(id)) {
                Some(sym) => {
                    let list = sym
                        .ext
                        .entry("swift_relationships".into())
                        .or_insert_with(|| ext::array([]));
                    if let Some(a) = list.as_array_mut() {
                        a.push(record);
                    }
                }
                None => loose.push(record),
            }
        }
    }
    let Some(first) = symbols.values_mut().next() else {
        return;
    };
    first.ext.insert(
        "swift_graphs".into(),
        ext::array(graphs.iter().map(ext::graph_head)),
    );
    if !loose.is_empty() {
        first
            .ext
            .insert("swift_relationships_unattached".into(), ext::array(loose));
    }
    if !synthesized.is_empty() {
        first
            .ext
            .insert("swift_synthesized_symbols".into(), ext::array(synthesized));
    }
}
