//! Unit tests for `select`, kept beside the code they check.

use super::*;
use rusqlite::Connection;
use sea_query::SqliteQueryBuilder;

/// The query plan of `select` against an empty store, one detail line per step.
fn plan(select: &SelectStatement) -> Vec<String> {
    let conn = Connection::open_in_memory().unwrap();
    crate::store::schema::create(&conn).unwrap();
    let sql = format!(
        "EXPLAIN QUERY PLAN {}",
        select.to_string(SqliteQueryBuilder)
    );
    let statement = conn.prepare(&sql).unwrap();
    let rows = { statement }
        .query_map([], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<Vec<String>>>()
        .unwrap();
    rows
}

#[test]
fn reading_symbols_seeks_both_primary_keys_without_a_scan_or_a_sort() {
    let steps = plan(&sel_symbols(1));
    let seeks = |table: &str| {
        let prefix = format!("SEARCH {table} USING INDEX sqlite_autoindex_{table}_1");
        steps.iter().any(|step| step.starts_with(&prefix))
    };
    assert!(seeks("symbol"), "{steps:?}");
    assert!(seeks("source_file"), "{steps:?}");
    assert!(
        !steps
            .iter()
            .any(|s| s.starts_with("SCAN") || s.contains("TEMP B-TREE")),
        "{steps:?}"
    );
}
