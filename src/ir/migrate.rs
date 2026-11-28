//! Numbered migrations for the IR tables. Opening a database applies every migration above the
//! version it records in `schema_version`, in order, each in its own transaction. A database
//! recording a version above the newest migration this binary knows is refused, because this
//! binary cannot tell what that newer schema means.

use super::schema;
use crate::store::db;
use anyhow::{Result, bail};
use rusqlite::{Connection, OpenFlags};
use sea_query::{ColumnDef, Expr, Func, Iden, Query, Table};
use std::path::Path;

#[derive(Iden, Clone, Copy)]
enum SchemaVersion {
    Table,
    Version,
    Name,
}

/// One schema step. `version` numbers are consecutive from 1 and never reused.
struct Migration {
    version: i64,
    name: &'static str,
    up: fn(&Connection) -> rusqlite::Result<()>,
}

const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "create_ir_tables",
    up: schema::create,
}];

/// The newest schema version this binary knows.
pub fn latest() -> i64 {
    MIGRATIONS.last().map_or(0, |m| m.version)
}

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
             use a newer super-ast"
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

#[cfg(test)]
mod tests {
    use super::*;

    fn versions(conn: &Connection) -> Vec<(i64, String)> {
        let mut q = Query::select();
        q.columns([SchemaVersion::Version, SchemaVersion::Name])
            .from(SchemaVersion::Table)
            .order_by(SchemaVersion::Version, sea_query::Order::Asc);
        db::fetch(conn, &q, |row| Ok((row.get(0)?, row.get(1)?))).unwrap()
    }

    #[test]
    fn a_fresh_database_gets_every_migration_recorded_once() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();
        assert_eq!(versions(&conn), vec![(1, "create_ir_tables".to_string())]);
        assert_eq!(current_version(&conn).unwrap(), latest());
    }

    #[test]
    fn a_database_from_a_newer_binary_is_refused_and_left_alone() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        let mut future = Query::insert();
        future
            .into_table(SchemaVersion::Table)
            .columns([SchemaVersion::Version, SchemaVersion::Name])
            .values_panic([2i64.into(), "future".into()]);
        db::exec(&conn, &future).unwrap();
        let err = migrate(&mut conn).unwrap_err().to_string();
        assert!(err.contains("newer than this binary supports (1)"), "{err}");
        assert_eq!(current_version(&conn).unwrap(), 2);
    }

    #[test]
    fn migrations_are_numbered_consecutively_from_one() {
        for (i, m) in MIGRATIONS.iter().enumerate() {
            assert_eq!(m.version, i as i64 + 1);
        }
    }

    #[test]
    fn open_existing_refuses_a_missing_file_instead_of_creating_it() {
        let dir = std::env::temp_dir().join(format!("super-ast-migrate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("missing.db");
        let _ = std::fs::remove_file(&path);
        assert!(open_existing(&path).is_err());
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
