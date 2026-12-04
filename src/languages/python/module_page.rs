//! The module page kind, and the tree the module pages form. Every module entry is placed under its
//! dotted path, with module stubs for the ancestors no page holds. The tree is built by folding the
//! placements, so no step changes a value it was given.

use super::dialect;
use super::model::{Item, Object, PySig};
use crate::base::html::Entry;
use anyhow::{Result, ensure};
use std::collections::BTreeMap;

/// The object a module entry becomes.
pub(super) fn item() -> Item {
    Item::Module
}

/// The module objects of the pages, keyed by their top-level name. Pages that hold no module
/// object are skipped by the placement, so the pages may hold anything else as well.
pub(super) fn read(pages: &[&str]) -> Result<BTreeMap<String, Object>> {
    ensure!(!pages.is_empty(), "no python HTML pages given");
    let entries = pages
        .iter()
        .map(|text| dialect::read_page(text))
        .collect::<Result<Vec<_>>>()?;
    let roots = entries
        .into_iter()
        .flatten()
        .filter(|e| e.kind == "module")
        .fold(Vec::new(), place);
    ensure!(
        !roots.is_empty(),
        "no mkdocstrings-python module pages among the inputs (div.doc-object.doc-module)"
    );
    roots_as_objects(&roots)
}

/// Places a module entry at its dotted path in the tree `level`.
fn place(level: Vec<Entry<PySig>>, item: Entry<PySig>) -> Vec<Entry<PySig>> {
    let path = item.path.clone();
    let segs: Vec<&str> = path.split('.').collect();
    place_at(level, &segs, item)
}

/// Places `item` under `level` at the path `segs`. A missing ancestor gets a module stub, and the
/// entry at the last segment is replaced by `item`.
fn place_at(level: Vec<Entry<PySig>>, segs: &[&str], item: Entry<PySig>) -> Vec<Entry<PySig>> {
    let Some((seg, rest)) = segs.split_first() else {
        return level;
    };
    let (level, at) = match level.iter().rposition(|e| e.name == *seg) {
        Some(i) => (level, i),
        None => {
            let at = level.len();
            (appended(level, stub(seg)), at)
        }
    };
    level
        .into_iter()
        .enumerate()
        .fold(
            (Vec::new(), Some(item)),
            |(out, pending), (i, e)| match pending {
                Some(item) if i == at => (appended(out, merge(e, rest, item)), None),
                pending => (appended(out, e), pending),
            },
        )
        .0
}

/// The entry that takes the place of `slot` for the path `rest`. With no segments left, `item`
/// replaces the slot and keeps the members the slot held that `item` does not name. Otherwise the
/// slot stays and `item` is placed among its members.
fn merge(slot: Entry<PySig>, rest: &[&str], item: Entry<PySig>) -> Entry<PySig> {
    if rest.is_empty() {
        let members = slot.members.into_iter().fold(item.members, |acc, child| {
            if acc.iter().any(|m| m.name == child.name) {
                acc
            } else {
                appended(acc, child)
            }
        });
        Entry { members, ..item }
    } else {
        Entry {
            members: place_at(slot.members, rest, item),
            ..slot
        }
    }
}

/// A module stub for an ancestor no page holds.
fn stub(name: &str) -> Entry<PySig> {
    Entry::new("module", name.to_string(), vec![], PySig::default())
}

/// The list with `item` added at its end.
fn appended<T>(items: Vec<T>, item: T) -> Vec<T> {
    items.into_iter().chain(std::iter::once(item)).collect()
}

/// The typed objects of the top-level entries, keyed by their names. A name held twice keeps the
/// later entry.
fn roots_as_objects(roots: &[Entry<PySig>]) -> Result<BTreeMap<String, Object>> {
    let named: BTreeMap<&str, &Entry<PySig>> = roots.iter().map(|e| (e.name.as_str(), e)).collect();
    named
        .into_iter()
        .map(|(n, e)| Ok((n.to_string(), Object::from_entry(e)?)))
        .collect()
}
