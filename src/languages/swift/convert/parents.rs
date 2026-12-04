//! The parent links of live symbols and the requirement kind of protocol members.

use super::live::Live;
use crate::languages::swift::dump::Graph;
use std::collections::{BTreeMap, BTreeSet};

/// The parent of each member and the protocol requirement kind of each requirement.
pub(crate) struct Links {
    /// The USR of the parent of each symbol whose parent is in the input.
    pub(crate) parent_usr: BTreeMap<String, String>,
    /// `required` or `optional` for each protocol requirement.
    pub(crate) req_kind: BTreeMap<String, &'static str>,
}

/// Reads the membership and requirement relationships between live symbols.
///
/// A link counts only when both ends are live, and a relationship that touches a synthesized
/// symbol is ignored. Repeated relationships are read once.
pub(crate) fn links(graphs: &[Graph], live: &Live) -> Links {
    let mut parent_usr = BTreeMap::new();
    let mut req_kind = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for g in graphs {
        for r in &g.relationships {
            if live.synth_usrs.contains(&r.source) || live.synth_usrs.contains(&r.target) {
                continue;
            }
            let key = (r.kind.clone(), r.source.clone(), r.target.clone());
            if !seen.insert(key) {
                continue;
            }
            match r.kind.as_str() {
                "memberOf" | "requirementOf" | "optionalRequirementOf" => {
                    if live.by_usr.contains_key(&r.source) && live.by_usr.contains_key(&r.target) {
                        parent_usr.insert(r.source.clone(), r.target.clone());
                    }
                    if r.kind == "requirementOf" {
                        req_kind.insert(r.source.clone(), "required");
                    } else if r.kind == "optionalRequirementOf" {
                        req_kind.insert(r.source.clone(), "optional");
                    }
                }
                _ => {}
            }
        }
    }
    Links {
        parent_usr,
        req_kind,
    }
}
