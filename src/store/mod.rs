//! Persistent SQLite store. Each import is one revision: the verbatim input bytes (a blob with
//! its SHA-256) plus every fact of the normalised snapshot as rows, so the original can always
//! be re-read and a snapshot can be rebuilt without it. See `schema.rs`.

pub mod db;
pub mod schema;
pub mod verify;

mod put;
mod read_members;
mod resolve;
mod revision;
mod revision_row;
mod scalars;
mod select;
mod select_values;
mod snapshot;
mod symbol_row;
mod symbols;
mod text;
mod time;
mod type_ctx;
mod type_refs;
mod type_refs_read;
mod write_symbol;
mod write_types;

#[cfg(test)]
mod tests;

use crate::adapters::InputFormat;
use anyhow::{Context, Result};
use rusqlite::Connection;
use std::path::Path;

/// One verbatim input of an import.
#[derive(Debug, Clone, PartialEq)]
pub struct RawInput {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// A revision's header and its raw inputs.
#[derive(Debug, Clone)]
pub struct Revision {
    pub language: String,
    pub format: InputFormat,
    pub tool: String,
    pub created_at: String,
    pub sha256: String,
    pub inputs: Vec<RawInput>,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
        Self::init(conn)
    }

    pub fn in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        schema::create(&conn)?;
        Ok(Store { conn })
    }
}
