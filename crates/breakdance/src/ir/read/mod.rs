//! The inverse of `load`: rebuilds a `model::Snapshot` from the `ir_` tables. Every field comes
//! back from its raw word or its type row, so a snapshot loaded and read back is equal to the
//! original. `ir check` reads both sides this way.

mod children;
mod symbol;
mod types;

#[cfg(test)]
mod tests;

use super::schema;
use crate::model::{Snapshot, SourceInfo, Unresolved};
use anyhow::{Context, Result};
use children::Children;
use rusqlite::Connection;
use symbol::symbol;

/// Rebuilds the snapshot with the given `ir_snapshot` id. Its child rows are read once for the
/// whole snapshot, so the cost does not grow with a query per symbol.
pub fn snapshot(conn: &Connection, snapshot_id: i64) -> Result<Snapshot> {
    let header = schema::snapshot(conn, snapshot_id)?
        .with_context(|| format!("no snapshot {snapshot_id} in this database"))?;
    let children = Children::load(conn, snapshot_id)?;
    let symbols = schema::symbols_of(conn, snapshot_id)?
        .iter()
        .map(|row| symbol(&children, row))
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
