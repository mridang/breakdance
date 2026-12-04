//! The return annotation of a callable, as the return rule compares it.

use crate::ir::schema::{signature_of, type_row};
use anyhow::Result;
use rusqlite::Connection;

/// The return annotation text of a callable, `None` when it has none.
pub struct ReturnType(Option<String>);

impl ReturnType {
    /// Reads the return annotation of a symbol.
    pub fn load(conn: &Connection, symbol_id: i64) -> Result<Self> {
        let type_id = signature_of(conn, symbol_id)?.and_then(|s| s.returns_type_id);
        match type_id {
            Some(id) => Ok(ReturnType(Some(type_row(conn, id)?.text))),
            None => Ok(ReturnType(None)),
        }
    }

    /// The detail for a return annotation that this callable had and the new one lacks, as
    /// `old -> (none)`. `None` for every other change of the return type.
    pub fn vanished_detail(&self, new: &ReturnType) -> Option<String> {
        match (&self.0, &new.0) {
            (Some(old), None) => Some(format!("{old} -> (none)")),
            _ => None,
        }
    }
}
