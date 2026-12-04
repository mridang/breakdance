//! The signature of a callable, read into the facts the rules compare.

use crate::ir::schema::{attributes_of, signature_of, type_row};
use crate::languages::php::rules::facts::param::Param;
use anyhow::Result;
use rusqlite::Connection;

/// The signature facts of a callable: its parameters, return type and by-reference flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Signature {
    /// Declared return type text, `None` when the callable declares none.
    pub(crate) returns: Option<String>,
    pub(crate) returns_by_ref: bool,
    /// Parameters in position order.
    pub(crate) params: Vec<Param>,
}

impl Signature {
    /// Reads the signature of the callable with the given symbol id, `None` when it has none.
    pub(crate) fn read(conn: &Connection, symbol_id: i64) -> Result<Option<Self>> {
        let Some(row) = signature_of(conn, symbol_id)? else {
            return Ok(None);
        };
        let returns = match row.returns_type_id {
            Some(id) => Some(type_row(conn, id)?.text),
            None => None,
        };
        let returns_by_ref = attributes_of(conn, symbol_id)?
            .iter()
            .any(|a| a.key == "ext.returns_by_ref" && a.value == "true");
        Ok(Some(Signature {
            returns,
            returns_by_ref,
            params: Param::read_all(conn, symbol_id)?,
        }))
    }

    /// The declared return type text, `None` when the callable declares none.
    pub(crate) fn returns_text(&self) -> Option<&str> {
        self.returns.as_deref()
    }
}
