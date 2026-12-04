//! Gives nested symbols their closest enclosing namespace as parent, and marks everything under an
//! internal namespace as internal.

use super::merge::Merge;
use crate::model::Kind;
use std::collections::{BTreeMap, BTreeSet};

/// Sets the parent of each nested symbol without one, then propagates the internal mark down the
/// parent chain.
pub(crate) fn propagate(m: &mut Merge<'_>) {
    let ns_ids: BTreeSet<String> = m
        .syms
        .values()
        .filter(|s| matches!(s.kind, Kind::Class | Kind::Mixin | Kind::Interface))
        .map(|s| s.id.clone())
        .collect();
    for s in m.syms.values_mut() {
        let nested = matches!(
            s.kind,
            Kind::Class | Kind::Mixin | Kind::Interface | Kind::Constant | Kind::TypeAlias
        );
        if nested && s.parent.is_none() {
            let mut cur = s.id.as_str();
            while let Some((p, _)) = cur.rsplit_once("::") {
                if ns_ids.contains(p) {
                    s.parent = Some(p.to_string());
                    break;
                }
                cur = p;
            }
        }
    }
    let internal: BTreeSet<String> = m
        .syms
        .values()
        .filter(|s| s.internal)
        .map(|s| s.id.clone())
        .collect();
    let parents: BTreeMap<String, Option<String>> = m
        .syms
        .iter()
        .map(|(k, s)| (k.clone(), s.parent.clone()))
        .collect();
    for s in m.syms.values_mut() {
        let mut p = s.parent.clone();
        while let Some(pid) = p {
            if internal.contains(&pid) {
                s.internal = true;
                break;
            }
            p = parents.get(&pid).cloned().flatten();
        }
    }
}
