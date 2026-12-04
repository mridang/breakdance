use super::*;

#[test]
fn the_query_filters_on_snapshot_and_visibility_through_indexes() {
    let conn = Connection::open_in_memory().unwrap();
    crate::ir::schema::create(&conn).unwrap();
    let explain = ExplainStatement::new()
        .statement(query(SnapshotPair { old: 1, new: 2 }))
        .query_plan();
    let plan = explain.to_string(SqliteQueryBuilder);
    let mut stmt = conn.prepare(&plan).unwrap();
    let details: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let joined = details.join(" | ");
    assert!(!joined.contains("SCAN ir_symbol"), "full scan: {joined}");
    assert!(
        joined.contains("ir_symbol_snapshot_visibility"),
        "plan: {joined}"
    );
    assert!(
        joined.contains("ir_symbol_snapshot_qualified_name"),
        "plan: {joined}"
    );
}
