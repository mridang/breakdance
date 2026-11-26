//! Thin glue between sea-query statements and rusqlite: every statement in the crate is built
//! with the typed builder, rendered for SQLite and run through these helpers.

use rusqlite::{Connection, Row};
use sea_query::{SchemaStatementBuilder, SqliteQueryBuilder};
use sea_query_rusqlite::RusqliteBinder;

/// Runs a built INSERT / UPDATE / DELETE (or `WITH` wrapping one); returns the rows changed.
pub fn exec<B: RusqliteBinder>(conn: &Connection, stmt: &B) -> rusqlite::Result<usize> {
    let (sql, values) = stmt.build_rusqlite(SqliteQueryBuilder);
    conn.prepare_cached(&sql)?.execute(&*values.as_params())
}

/// Runs a built SELECT and maps every row.
pub fn fetch<B: RusqliteBinder, T>(
    conn: &Connection,
    stmt: &B,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> rusqlite::Result<Vec<T>> {
    let (sql, values) = stmt.build_rusqlite(SqliteQueryBuilder);
    let mut prepared = conn.prepare_cached(&sql)?;
    let rows = prepared.query_map(&*values.as_params(), map)?;
    rows.collect()
}

/// Runs a built SELECT expected to return at most one row.
pub fn fetch_one<B: RusqliteBinder, T>(
    conn: &Connection,
    stmt: &B,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> rusqlite::Result<Option<T>> {
    Ok(fetch(conn, stmt, map)?.into_iter().next())
}

/// Creates a table or an index from a builder statement.
pub fn create<S: SchemaStatementBuilder>(conn: &Connection, stmt: &S) -> rusqlite::Result<()> {
    conn.execute(&stmt.build(SqliteQueryBuilder), [])
        .map(|_| ())
}
