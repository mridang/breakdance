//! Shared fixtures and helpers for the Rust adapter and rule tests.

use rusqlite::Connection;
use sea_query::{ExplainStatement, SelectStatement, SqliteQueryBuilder};
use breakdance::model::{Snapshot, TypeRef};

use super::*;

/// Sets the parameters and return type of a function or method, all positional.
pub fn signature(snap: &mut Snapshot, id: &str, params: &[(&str, &str)], returns: Option<&str>) {
    symbol_mut(snap, id).signature = Some(breakdance::model::Signature {
        params: params
            .iter()
            .map(|(name, ty)| breakdance::model::Param {
                name: name.to_string(),
                kind: breakdance::model::ParamKind::Positional,
                ty: Some(TypeRef::text(*ty)),
                optional: false,
                default: None,
            })
            .collect(),
        returns: returns.map(TypeRef::text),
        throws: vec![],
    });
}

/// The detail lines of the query plan, for every query that reads one snapshot's symbols.
pub fn plan_details(query: SelectStatement) -> String {
    let conn = Connection::open_in_memory().unwrap();
    breakdance::ir::schema::create(&conn).unwrap();
    let explain = ExplainStatement::new().statement(query).query_plan();
    let plan = explain.to_string(SqliteQueryBuilder);
    let mut stmt = conn.prepare(&plan).unwrap();
    let details: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    details.join(" | ")
}
