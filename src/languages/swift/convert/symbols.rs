//! Builds the symbol record of every live symbol, with its parent and its requirement links.

use super::live::Live;
use super::parents::Links;
use super::symbol::build_symbol;
use crate::languages::swift::ext;
use crate::model::{Symbol, Unresolved};
use std::collections::{BTreeMap, BTreeSet};

/// Builds every live symbol, keyed by its id.
///
/// A symbol whose parent is not in the input keeps its would-be container id in `ext["container"]`.
/// A protocol requirement is marked `required` or `optional`, and an optional one gains the
/// `optional` modifier.
pub(crate) fn build_all(
    live: &Live,
    links: &Links,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
    unresolved: &mut Vec<Unresolved>,
) -> BTreeMap<String, Symbol> {
    let mut symbols = BTreeMap::new();
    for (usr, (s, _)) in &live.by_usr {
        let id = ids[usr].clone();
        let mut sym = build_symbol(s, &id, own, ids, unresolved);
        sym.parent = links.parent_usr.get(usr).and_then(|p| ids.get(p)).cloned();
        if sym.parent.is_none() && s.path.len() > 1 {
            let container = id
                .rsplit_once('.')
                .map(|x| x.0.to_string())
                .unwrap_or_default();
            sym.ext.insert("container".into(), ext::text(&container));
        }
        if let Some(k) = links.req_kind.get(usr) {
            sym.ext.insert("protocol_requirement".into(), ext::text(k));
            if *k == "optional" {
                sym.modifiers.push("optional".into());
            }
        }
        symbols.insert(id, sym);
    }
    symbols
}
