//! One parameter of a callable, read into the facts the rules compare.

use crate::ir::schema::{ParamRow, params_of, type_row};
use anyhow::Result;
use rusqlite::Connection;

/// One parameter's facts: its name, type and the flags the rules compare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Param {
    pub(crate) name: String,
    /// Passed by reference rather than by value.
    pub(crate) by_ref: bool,
    /// Has a default value, or is variadic; a caller may omit it.
    pub(crate) optional: bool,
    pub(crate) variadic: bool,
    /// Declared type text, empty when the parameter has no type.
    pub(crate) ty: String,
}

impl Param {
    /// Reads the parameters of the callable with the given symbol id, in position order.
    pub(crate) fn read_all(conn: &Connection, symbol_id: i64) -> Result<Vec<Self>> {
        params_of(conn, symbol_id)?
            .into_iter()
            .map(|row| Param::read(conn, row))
            .collect()
    }

    /// Reads one parameter row into the facts the rules compare.
    fn read(conn: &Connection, row: ParamRow) -> Result<Self> {
        let ty = match row.type_id {
            Some(id) => type_row(conn, id)?.text,
            None => String::new(),
        };
        Ok(Param {
            name: row.name,
            by_ref: row.source_kind == "by_ref",
            optional: row.optional,
            variadic: row.source_kind == "variadic",
            ty,
        })
    }

    /// A caller must pass the parameter: it is neither optional nor variadic.
    pub(crate) fn is_required(&self) -> bool {
        !self.optional && !self.variadic
    }

    /// A caller may omit the parameter: it is optional and not variadic.
    pub(crate) fn is_optional_positional(&self) -> bool {
        self.optional && !self.variadic
    }

    /// The kind word a message shows: `variadic` or `positional`.
    pub(crate) fn kind_word(&self) -> &'static str {
        if self.variadic {
            "variadic"
        } else {
            "positional"
        }
    }

    /// The type as a message shows it: `no type` when the type text is empty.
    pub(crate) fn type_label(&self) -> &str {
        if self.ty.is_empty() {
            "no type"
        } else {
            &self.ty
        }
    }
}
