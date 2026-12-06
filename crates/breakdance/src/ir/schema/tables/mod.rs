mod bounds;
mod header;
mod indexes;
mod params;
mod relations;
mod symbol;

use bounds::{bound_table, modifier_table};
use header::{snapshot_table, ty_table, type_arg_table};
use indexes::index_statements;
use params::{param_table, throws_table, type_param_table};
use relations::{attribute_table, relation_table, unresolved_table};
use symbol::{signature_table, symbol_table};

use crate::store::db;
use rusqlite::Connection;

/// Creates every `ir_` table and index (idempotent). Migration 1 runs this.
pub fn create(conn: &Connection) -> rusqlite::Result<()> {
    let snapshot = snapshot_table();
    let ty = ty_table();
    let type_arg = type_arg_table();
    let symbol = symbol_table();
    let signature = signature_table();
    let param = param_table();
    let throws = throws_table();
    let type_param = type_param_table();
    let bound = bound_table();
    let modifier = modifier_table();
    let relation = relation_table();
    let attribute = attribute_table();
    let unresolved = unresolved_table();
    let indexes = index_statements();

    for table in [
        &snapshot,
        &ty,
        &type_arg,
        &symbol,
        &signature,
        &param,
        &throws,
        &type_param,
        &bound,
        &modifier,
        &relation,
        &attribute,
        &unresolved,
    ] {
        db::create(conn, table)?;
    }
    for idx in &indexes {
        db::create(conn, idx)?;
    }
    Ok(())
}
