//! The relationships between symbols: supertypes on the source symbol, and the extension facts
//! (overrides, default implementations, extended types) recorded as extension entries.

use super::live::Live;
use super::supertype::record;
use crate::languages::swift::dump::{Graph, Rel};
use crate::languages::swift::ext;
use crate::model::{Symbol, Unresolved};
use std::collections::{BTreeMap, BTreeSet};

/// Attaches every relationship of the graphs to its source symbol.
///
/// Relationships touching a synthesized symbol are dropped. A relationship whose source is not a
/// live symbol is reported as unresolved, except for kinds that carry no source symbol.
pub(crate) fn attach(
    graphs: &[Graph],
    live: &Live,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
    symbols: &mut BTreeMap<String, Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    let mut seen = BTreeSet::new();
    for g in graphs {
        for r in &g.relationships {
            if live.synth_usrs.contains(&r.source) || live.synth_usrs.contains(&r.target) {
                continue;
            }
            if !seen.insert((r.kind.clone(), r.source.clone(), r.target.clone())) {
                continue;
            }
            let src_id = ids.get(&r.source);
            match r.kind.as_str() {
                "memberOf" | "requirementOf" | "optionalRequirementOf" => {
                    if src_id.is_none() {
                        unresolved.push(unknown_source(r));
                    }
                }
                "conformsTo" | "inheritsFrom" => {
                    let Some(sid) = src_id else {
                        unresolved.push(unknown_source(r));
                        continue;
                    };
                    record(r, sid, live, ids, own, symbols);
                }
                "overrides" | "defaultImplementationOf" => {
                    let Some(sid) = src_id else { continue };
                    let name = match ids.get(&r.target) {
                        Some(t) => t.clone(),
                        None => r.fallback.clone().unwrap_or_else(|| r.target.clone()),
                    };
                    let key = if r.kind == "overrides" {
                        "overrides"
                    } else {
                        "default_implementation_of"
                    };
                    symbols
                        .get_mut(sid)
                        .expect("source id exists")
                        .ext
                        .insert(key.into(), ext::text(&name));
                }
                "extensionTo" => {
                    let Some(sid) = src_id else { continue };
                    let name = r.fallback.clone().unwrap_or_else(|| r.target.clone());
                    symbols
                        .get_mut(sid)
                        .expect("source id exists")
                        .ext
                        .insert("extends".into(), ext::text(&name));
                }
                other => {
                    unresolved.push(Unresolved {
                        symbol: src_id.cloned(),
                        reason: format!("unmapped relationship kind {other}"),
                    });
                }
            }
        }
    }
}

/// The unresolved entry for a relationship whose source symbol is not in the input.
fn unknown_source(r: &Rel) -> Unresolved {
    Unresolved {
        symbol: None,
        reason: format!("{} relationship with unknown source {}", r.kind, r.source),
    }
}
