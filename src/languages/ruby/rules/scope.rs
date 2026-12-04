//! Pairs a member with its twin in the other scope, so a method that changed between instance and
//! singleton is not a removal.

use super::symbols::{Symbols, separator};
use crate::ir::schema::SymbolRow;
use crate::ir::vocab::{SymbolKind, Visibility};

/// The member of the other scope with the same name: `A#m` for `A.m` and `A.m` for `A#m`. Ruby
/// names a singleton method and an instance method of one name with different separators, so a
/// method that moved between the two has no symbol under its old name in the new snapshot.
pub(crate) fn scope_twin_of<'a>(row: &SymbolRow, new: &'a Symbols) -> Option<&'a SymbolRow> {
    if !matches!(row.kind, Some(SymbolKind::Method | SymbolKind::Property))
        || new.contains_key(&row.qualified_name)
    {
        return None;
    }
    let parent = row.parent_name.as_deref()?;
    let other = match separator(row)? {
        "#" => ".",
        "." => "#",
        _ => return None,
    };
    new.get(&format!("{parent}{other}{}", row.name))
}

/// Public members whose scope changed, each as (old, new). `from_instance` picks the direction.
pub(crate) fn scope_changed<'a>(
    old: &'a Symbols,
    new: &'a Symbols,
    from_instance: bool,
) -> Vec<(&'a SymbolRow, &'a SymbolRow)> {
    let from = if from_instance { "#" } else { "." };
    old.values()
        .filter(|o| o.visibility == Some(Visibility::Public) && separator(o) == Some(from))
        .filter_map(|o| scope_twin_of(o, new).map(|n| (o, n)))
        .collect()
}
