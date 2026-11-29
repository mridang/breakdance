//! Places a read object under its parent path so nested objects nest under their module.

use super::*;

/// Puts `item` at `path`, creating module stubs for the path's ancestors. A module read
/// from its own page keeps the members a sibling page already placed under it.
pub(super) fn place(roots: &mut BTreeMap<String, Item>, path: &str, item: Item) {
    let segs: Vec<&str> = path.split('.').collect();
    let (last, ancestors) = segs.split_last().expect("split yields one segment");
    let mut level = roots;
    for seg in ancestors {
        level = &mut level
            .entry((*seg).to_string())
            .or_insert_with(Item::stub_module)
            .members;
    }
    let slot = level
        .entry((*last).to_string())
        .or_insert_with(Item::stub_module);
    let kept = std::mem::take(&mut slot.members);
    *slot = item;
    for (name, child) in kept {
        slot.members.entry(name).or_insert(child);
    }
}
