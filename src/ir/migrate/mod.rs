//! Numbered migrations for the IR tables. Opening a database applies every migration above the
//! version it records in `schema_version`, in order, each in its own transaction. A database
//! recording a version above the newest migration this binary knows is refused, because this
//! binary cannot tell what that newer schema means.

mod steps;
#[cfg(test)]
mod tests;

pub use steps::latest;
use steps::{MIGRATIONS, SchemaVersion};

use crate::store::db;
use anyhow::{Result, bail};
use rusqlite::{Connection, OpenFlags};
use sea_query::{ColumnDef, Expr, Func, Query, Table};
use std::path::Path;

/// Applies every pending migration. Refuses a database that is newer than this binary.
pub fn migrate(conn: &mut Connection) -> Result<()> {
    let create = Table::create()
        .table(SchemaVersion::Table)
        .if_not_exists()
        .col(
            ColumnDef::new(SchemaVersion::Version)
                .integer()
                .not_null()
                .primary_key(),
        )
        .col(ColumnDef::new(SchemaVersion::Name).text().not_null())
        .to_owned();
    db::create(conn, &create)?;

    let current = current_version(conn)?;
    let latest = latest();
    if current > latest {
        bail!(
            "database schema version {current} is newer than this binary supports ({latest}); \
             use a newer breakdance"
        );
    }
    for migration in MIGRATIONS.iter().filter(|m| m.version > current) {
        let tx = conn.transaction()?;
        (migration.up)(&tx)?;
        let mut record = Query::insert();
        record
            .into_table(SchemaVersion::Table)
            .columns([SchemaVersion::Version, SchemaVersion::Name])
            .values_panic([migration.version.into(), migration.name.into()]);
        db::exec(&tx, &record)?;
        tx.commit()?;
    }
    Ok(())
}

/// The highest version recorded, or 0 for a database that has none.
pub fn current_version(conn: &Connection) -> Result<i64> {
    let mut q = Query::select();
    q.expr(Func::max(Expr::col(SchemaVersion::Version)))
        .from(SchemaVersion::Table);
    let max = db::fetch_one(conn, &q, |row| row.get::<_, Option<i64>>(0))?;
    Ok(max.flatten().unwrap_or(0))
}

/// Opens an existing database file for reading and writing, migrating it first.
pub fn open_existing(path: &Path) -> Result<Connection> {
    let mut conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    migrate(&mut conn)?;
    Ok(conn)
}

/// Opens a database file, creating it when missing, and migrates it.
pub fn open(path: &Path) -> Result<Connection> {
    let mut conn = Connection::open(path)?;
    migrate(&mut conn)?;
    Ok(conn)
}
