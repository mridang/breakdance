//! Follows superclass chains, so a member that moved to an ancestor is not reported as removed.

use super::symbols::{Symbols, separator};
use crate::ir::schema::{self, SymbolRow};
use crate::ir::vocab::{SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;

/// Longest superclass chain followed when looking for an inherited method.
pub(crate) const MAX_ANCESTORS: usize = 64;

/// The superclass recorded on a class, as its quoted name. `Object` and an empty value mean none.
pub(crate) fn superclass(conn: &Connection, symbol_id: i64) -> Result<Option<String>> {
    let found = schema::attributes_of(conn, symbol_id)?
        .into_iter()
        .find(|a| a.key == "ext.superclass")
        .map(|a| a.value);
    Ok(found
        .and_then(|text| serde_json::from_str::<String>(&text).ok())
        .filter(|name| !name.is_empty() && name != "Object"))
}

/// True when the new snapshot still defines the member on an ancestor of its class, so the
/// method stays callable through the subclass.
pub(crate) fn reachable_through_ancestor(
    conn: &Connection,
    row: &SymbolRow,
    new: &Symbols,
) -> Result<bool> {
    if !matches!(row.kind, Some(SymbolKind::Method | SymbolKind::Property)) {
        return Ok(false);
    }
    let (Some(parent), Some(sep)) = (row.parent_name.as_deref(), separator(row)) else {
        return Ok(false);
    };
    let mut class = parent.to_string();
    for _ in 0..MAX_ANCESTORS {
        let Some(class_row) = new.get(&class) else {
            return Ok(false);
        };
        let Some(sup) = superclass(conn, class_row.id)? else {
            return Ok(false);
        };
        let candidate = format!("{sup}{sep}{}", row.name);
        if let Some(found) = new.get(&candidate) {
            if found.visibility != Some(Visibility::Private) {
                return Ok(true);
            }
        }
        class = sup;
    }
    Ok(false)
}
