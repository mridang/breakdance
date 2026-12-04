//! Typed schema of the persistent store: one revision per import. The raw input is kept
//! verbatim in `revision.raw_blob` (several inputs are concatenated in order; `input_lengths`
//! splits them again), and every fact of the normalised snapshot is a row, so a snapshot can be
//! rebuilt without the blob.
//!
//! `type_ref.role`: ty, param, return, throw, bound, default, supertype, arg. `owner` is the
//! symbol id and `symbol_pos` that symbol's position (ids may repeat within a snapshot); `slot`
//! is the index of the param / type parameter / supertype the row belongs to; `position` the
//! order among siblings; `parent_ref` the ref_id of the type this one is an argument of; `label`

mod extras;
mod helpers;
mod idents;
mod indexes;
mod refs;
mod revision;
mod words;

pub use extras::{SymbolWord, Unresolved};
pub use idents::{Param, Revision, SourceFile, Symbol, TypeParam, TypeRef};

use indexes::index_statements;
use refs::{param_table, type_param_table, type_ref_table};
use revision::{Locations, revision_table, symbol_table};
use words::{symbol_word_table, unresolved_table};

use super::db;
use rusqlite::Connection;

/// Creates every table and index of the store (idempotent).
pub fn create(conn: &Connection) -> rusqlite::Result<()> {
    let revision = revision_table();
    let source_file = Locations::table();
    let symbol = symbol_table();
    let type_ref = type_ref_table();
    let param = param_table();
    let type_param = type_param_table();
    let symbol_word = symbol_word_table();
    let unresolved = unresolved_table();
    let indexes = index_statements();

    db::create(conn, &revision)?;
    db::create(conn, &source_file)?;
    db::create(conn, &symbol)?;
    Locations::add_columns(conn)?;
    db::create(conn, &type_ref)?;
    db::create(conn, &param)?;
    db::create(conn, &type_param)?;
    db::create(conn, &symbol_word)?;
    db::create(conn, &unresolved)?;
    for index in &indexes {
        db::create(conn, index)?;
    }
    Ok(())
}
