//! Symbol ids: the dotted name a symbol takes in the snapshot, with a suffix only on collisions.

use super::disambiguator::disambiguator;
use super::live::Live;
use crate::languages::swift::dump::Sym;
use std::collections::{BTreeMap, BTreeSet};

/// Assigns every live symbol its id, shallow symbols first so that children build on parent ids.
pub(crate) fn assign(
    live: &Live,
    parent_usr: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let by_usr = &live.by_usr;
    let mut order: Vec<&String> = by_usr.keys().collect();
    order.sort_by_key(|u| (by_usr[*u].0.path.len(), (*u).clone()));
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    let mut level_start = 0;
    while level_start < order.len() {
        let depth = by_usr[order[level_start]].0.path.len();
        let mut level_end = level_start;
        while level_end < order.len() && by_usr[order[level_end]].0.path.len() == depth {
            level_end += 1;
        }
        assign_level(&order[level_start..level_end], live, parent_usr, &mut ids);
        level_start = level_end;
    }
    ids
}

/// Assigns the ids of one depth. Symbols that share a base id get a suffix from their parameter
/// types or static-ness, and then a number when those do not separate them.
fn assign_level(
    level: &[&String],
    live: &Live,
    parent_usr: &BTreeMap<String, String>,
    ids: &mut BTreeMap<String, String>,
) {
    let by_usr = &live.by_usr;
    let mut groups: BTreeMap<String, Vec<&String>> = BTreeMap::new();
    for usr in level {
        let (s, module) = &by_usr[*usr];
        groups
            .entry(base_id(s, module, usr, parent_usr, ids))
            .or_default()
            .push(usr);
    }
    for (base, usrs) in groups {
        if usrs.len() == 1 {
            ids.insert(usrs[0].clone(), base);
            continue;
        }
        let mut used = BTreeSet::new();
        let mut keyed: Vec<(String, &String)> = usrs
            .iter()
            .map(|u| (disambiguator(&by_usr[*u].0), *u))
            .collect();
        keyed.sort();
        for (n, (dis, usr)) in keyed.into_iter().enumerate() {
            let mut id = format!("{base}~{dis}");
            if dis.is_empty() || !used.insert(id.clone()) {
                id = format!("{base}~{n}");
                used.insert(id.clone());
            }
            ids.insert(usr.clone(), id);
        }
    }
}

/// The id before any collision suffix: the parent's id plus the last name for a member, or the
/// module plus the qualified name otherwise. An extension member takes the extended module.
fn base_id(
    s: &Sym,
    module: &str,
    usr: &str,
    parents: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
) -> String {
    let last = s.path.last().cloned().unwrap_or_default();
    let suffix = if s.kind.identifier == "swift.extension" {
        "#extension"
    } else {
        ""
    };
    if let Some(pid) = parents.get(usr).and_then(|p| ids.get(p)) {
        return format!("{pid}.{last}{suffix}");
    }
    let prefix = s
        .ext_info
        .as_ref()
        .and_then(|e| e.module.clone())
        .unwrap_or_else(|| module.to_string());
    format!("{prefix}.{}{suffix}", s.path.join("."))
}
