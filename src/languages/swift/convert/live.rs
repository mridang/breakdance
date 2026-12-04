//! The live symbols of the graphs: one per USR, with the synthesized ones set aside.

use crate::languages::swift::dump::{Graph, Sym};
use std::collections::{BTreeMap, BTreeSet};

/// The symbols that take part in the snapshot, keyed by USR, with the skipped synthesized ones.
pub(crate) struct Live {
    /// Each live symbol with the module of the graph it came from. A repeated USR keeps its first
    /// copy.
    pub(crate) by_usr: BTreeMap<String, (Sym, String)>,
    /// The USRs of the synthesized symbols that were skipped.
    pub(crate) synth_usrs: BTreeSet<String>,
    /// How many distinct synthesized symbols were skipped.
    pub(crate) synthesized: usize,
}

/// Collects the live symbols of every graph and sets the synthesized ones aside.
///
/// A symbol whose USR contains `::SYNTHESIZED::` is skipped, because it is standard-library or
/// superclass noise that the package does not declare.
pub(crate) fn collect(graphs: &[Graph]) -> Live {
    let mut live = Live {
        by_usr: BTreeMap::new(),
        synth_usrs: BTreeSet::new(),
        synthesized: 0,
    };
    for g in graphs {
        for s in &g.symbols {
            let usr = &s.identifier.precise;
            if usr.contains("::SYNTHESIZED::") {
                if live.synth_usrs.insert(usr.clone()) {
                    live.synthesized += 1;
                }
                continue;
            }
            live.by_usr
                .entry(usr.clone())
                .or_insert_with(|| (s.clone(), g.module.name.clone()));
        }
    }
    live
}

/// Records on every symbol the generic parameters of its enclosing types, so that a member's
/// `T` is recognised as a generic parameter and not as a named type.
pub(crate) fn attach_outer_tparams(graphs: &[Graph], by_usr: &mut BTreeMap<String, (Sym, String)>) {
    let member_of: BTreeMap<String, String> = graphs
        .iter()
        .flat_map(|g| g.relationships.iter())
        .filter(|r| r.kind == "memberOf")
        .map(|r| (r.source.clone(), r.target.clone()))
        .collect();
    let outer: Vec<(String, Vec<String>)> = by_usr
        .keys()
        .map(|usr| (usr.clone(), enclosing_tparams(usr, &member_of, by_usr)))
        .collect();
    for (usr, names) in outer {
        if let Some((s, _)) = by_usr.get_mut(&usr) {
            s.outer_tparams = names;
        }
    }
}

/// The generic parameter names of every enclosing type of a symbol, nearest first.
///
/// The walk stops after 64 levels, which is deeper than any real nesting.
fn enclosing_tparams(
    usr: &str,
    member_of: &BTreeMap<String, String>,
    by_usr: &BTreeMap<String, (Sym, String)>,
) -> Vec<String> {
    let mut names = vec![];
    let mut cur = member_of.get(usr).cloned();
    for _ in 0..64 {
        let Some(u) = cur else { break };
        if let Some((s, _)) = by_usr.get(&u) {
            names.extend(
                s.generics
                    .iter()
                    .flat_map(|g| g.parameters.iter().map(|p| p.name.clone())),
            );
        }
        cur = member_of.get(&u).cloned();
    }
    names
}
