//! Places a read object under its parent path so nested objects nest under their module.

use super::dialect::PySig;
use crate::base::html::Entry;

/// Puts `item` at its dotted path, creating module stubs for the path's ancestors. A module read
/// from its own page keeps the members a sibling page already placed under it.
pub(super) fn place(roots: &mut Vec<Entry<PySig>>, item: Entry<PySig>) {
    let path = item.path.clone();
    let segs: Vec<&str> = path.split('.').collect();
    let (last, ancestors) = segs.split_last().expect("split yields one segment");
    let mut level = roots;
    for seg in ancestors {
        level = &mut stub_at(level, seg).members;
    }
    let slot = stub_at(level, last);
    let kept = std::mem::take(&mut slot.members);
    *slot = item;
    for child in kept {
        if !slot.members.iter().any(|m| m.name == child.name) {
            slot.members.push(child);
        }
    }
}

/// The entry named `name` at this level, creating a module stub when the level has none.
fn stub_at<'a>(level: &'a mut Vec<Entry<PySig>>, name: &str) -> &'a mut Entry<PySig> {
    let index = match level.iter().rposition(|e| e.name == name) {
        Some(i) => i,
        None => {
            level.push(Entry::new(
                "module",
                name.to_string(),
                vec![],
                PySig::default(),
            ));
            level.len() - 1
        }
    };
    &mut level[index]
}
