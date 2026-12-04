//! Path and type-text helpers over the loaded rows: a symbol's path, its display form, its type
//! text and base names.

use crate::ir::schema::{self, SymbolRow};
use anyhow::Result;
use rusqlite::Connection;

/// `parent.name`, or `.name` for a root member, the key the Cozo rules used.
pub(crate) fn path_of(row: &SymbolRow) -> String {
    format!("{}.{}", row.parent_name.as_deref().unwrap_or(""), row.name)
}

/// The path as a reader sees it: `greet`, `Store.get`.
pub(crate) fn display(path: &str) -> String {
    path.strip_prefix('.').unwrap_or(path).to_string()
}

/// The text of a stored type, or `None` when the row has no type.
pub(crate) fn type_text(conn: &Connection, type_id: Option<i64>) -> Result<Option<String>> {
    type_id
        .map(|id| schema::type_row(conn, id).map(|t| t.text))
        .transpose()
}

/// The canonical name of a base: the target's name when the reference resolved, else its text.
pub(crate) fn base_name(conn: &Connection, type_id: i64) -> Result<String> {
    let row = schema::type_row(conn, type_id)?;
    Ok(row.target_name.unwrap_or(row.text))
}
