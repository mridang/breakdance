//! Thin glue between sea-query statements and rusqlite: every statement in the crate is built
//! with the typed builder, rendered for SQLite and run through these helpers.

use rusqlite::types::{Null, ToSqlOutput};
use rusqlite::{Connection, Row, ToSql, params_from_iter};
use sea_query::{
    OptionEnum, QueryStatementWriter, SchemaStatementBuilder, SqliteQueryBuilder, Value,
};

/// One sea-query value bound as a rusqlite parameter.
#[derive(Debug, Clone, PartialEq)]
pub struct Bound(pub Value);

impl ToSql for Bound {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        match &self.0 {
            Value::Bool(v) => v.to_sql(),
            Value::TinyInt(v) => v.to_sql(),
            Value::SmallInt(v) => v.to_sql(),
            Value::Int(v) => v.to_sql(),
            Value::BigInt(v) => v.to_sql(),
            Value::TinyUnsigned(v) => v.to_sql(),
            Value::SmallUnsigned(v) => v.to_sql(),
            Value::Unsigned(v) => v.to_sql(),
            Value::BigUnsigned(Some(v)) => i64::try_from(*v)
                .map(ToSqlOutput::from)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into())),
            Value::BigUnsigned(None) => Null.to_sql(),
            Value::Float(v) => v.to_sql(),
            Value::Double(v) => v.to_sql(),
            Value::String(Some(v)) => v.as_str().to_sql(),
            Value::Enum(OptionEnum::Some(v)) => v.value.as_ref().to_sql(),
            Value::Char(Some(v)) => Ok(ToSqlOutput::from(v.to_string())),
            Value::Bytes(Some(v)) => v.as_slice().to_sql(),
            Value::String(None) | Value::Enum(OptionEnum::None(_)) | Value::Char(None) => {
                Null.to_sql()
            }
            Value::Bytes(None) => Null.to_sql(),
            #[allow(unreachable_patterns)]
            other => Err(rusqlite::Error::ToSqlConversionFailure(
                format!("unsupported value {other:?}").into(),
            )),
        }
    }
}

/// The SQL text and bound parameters of a built statement.
fn render<B: QueryStatementWriter>(stmt: &B) -> (String, Vec<Bound>) {
    let (sql, values) = stmt.build(SqliteQueryBuilder);
    (sql, values.into_iter().map(Bound).collect())
}

/// Runs a built INSERT / UPDATE / DELETE (or `WITH` wrapping one); returns the rows changed.
pub fn exec<B: QueryStatementWriter>(conn: &Connection, stmt: &B) -> rusqlite::Result<usize> {
    let (sql, values) = render(stmt);
    conn.prepare_cached(&sql)?
        .execute(params_from_iter(values.iter()))
}

/// Runs a built SELECT and maps every row.
pub fn fetch<B: QueryStatementWriter, T>(
    conn: &Connection,
    stmt: &B,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> rusqlite::Result<Vec<T>> {
    let (sql, values) = render(stmt);
    let mut prepared = conn.prepare_cached(&sql)?;
    let rows = prepared.query_map(params_from_iter(values.iter()), map)?;
    rows.collect()
}

/// Runs a built SELECT expected to return at most one row.
pub fn fetch_one<B: QueryStatementWriter, T>(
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

#[cfg(test)]
#[path = "db.test.rs"]
mod tests;
