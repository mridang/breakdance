//! The inverse of `load`: rebuilds a `model::Snapshot` from the `ir_` tables. Every field comes
//! back from its raw word or its type row, so a snapshot loaded and read back is equal to the
//! original. `ir check` reads both sides this way.

mod symbol;
mod types;

#[cfg(test)]
mod tests;

pub use types::type_ref;

use super::schema;
use crate::model::{Snapshot, SourceInfo, Unresolved};
use anyhow::{Context, Result};
use rusqlite::Connection;
use symbol::symbol;

/// Rebuilds the snapshot with the given `ir_snapshot` id.
pub fn snapshot(conn: &Connection, snapshot_id: i64) -> Result<Snapshot> {
    let header = schema::snapshot(conn, snapshot_id)?
        .with_context(|| format!("no snapshot {snapshot_id} in this database"))?;
    let symbols = schema::symbols_of(conn, snapshot_id)?
        .iter()
        .map(|row| symbol(conn, row))
        .collect::<Result<Vec<_>>>()?;
    let unresolved = schema::unresolved_of(conn, snapshot_id)?
        .into_iter()
        .map(|u| Unresolved {
            symbol: u.symbol,
            reason: u.reason,
        })
        .collect();
    Ok(Snapshot {
        schema_version: u32::try_from(header.schema_version).context("schema version")?,
        language: header.language,
        package: header.package,
        source: SourceInfo {
            tool: header.tool,
            tool_version: header.tool_version,
            format_version: header.format_version,
        },
        symbols,
        unresolved,
    })
}
