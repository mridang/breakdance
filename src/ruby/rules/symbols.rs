//! Loads one snapshot's symbols keyed by qualified name, and the membership tests the rules share.

use crate::ir::schema::{self, SymbolRow};
use crate::ir::vocab::{SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeMap;

/// Every symbol of one snapshot, keyed by qualified name.
pub(crate) type Symbols = BTreeMap<String, SymbolRow>;

/// Loads every symbol of one snapshot, keyed by qualified name.
pub(crate) fn symbols(conn: &Connection, snapshot: i64) -> Result<Symbols> {
    Ok(schema::symbols_of(conn, snapshot)?
        .into_iter()
        .map(|row| (row.qualified_name.clone(), row))
        .collect())
}

/// Each old symbol paired with the new symbol of the same qualified name.
pub(crate) fn matched<'a>(
    old: &'a Symbols,
    new: &'a Symbols,
) -> Vec<(&'a SymbolRow, &'a SymbolRow)> {
    old.values()
        .filter_map(|o| new.get(&o.qualified_name).map(|n| (o, n)))
        .collect()
}

/// True for a method or constructor, the symbols that take parameters.
pub(crate) fn callable(row: &SymbolRow) -> bool {
    matches!(row.kind, Some(SymbolKind::Method | SymbolKind::Constructor))
}

/// Access levels in order of width. Internal has no place in the order, so it is not compared.
pub(crate) fn rank(v: Visibility) -> Option<u8> {
    match v {
        Visibility::Public => Some(2),
        Visibility::Protected => Some(1),
        Visibility::Private => Some(0),
        Visibility::Internal => None,
    }
}

/// True for a class or a module, the kinds that hold members.
pub(crate) fn is_namespace(kind: SymbolKind) -> bool {
    matches!(kind, SymbolKind::Class | SymbolKind::Mixin)
}

/// The separator between a class and a member in a qualified name: `#` or `.`.
pub(crate) fn separator(row: &SymbolRow) -> Option<&str> {
    let parent = row.parent_name.as_deref()?;
    let rest = row.qualified_name.strip_prefix(parent)?;
    rest.strip_suffix(row.name.as_str())
}
