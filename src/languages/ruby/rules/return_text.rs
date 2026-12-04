//! Reads the declared return type text of a method, when its signature has one.

use crate::ir::schema;
use anyhow::Result;
use rusqlite::Connection;

/// The written return type of a method, when the signature declares one.
pub(crate) fn return_text(conn: &Connection, symbol_id: i64) -> Result<Option<String>> {
    match schema::signature_of(conn, symbol_id)?.and_then(|s| s.returns_type_id) {
        Some(ty) => Ok(Some(schema::type_row(conn, ty)?.text)),
        None => Ok(None),
    }
}
