//! Checks that the rule queries read one snapshot through the schema indexes.

use rusqlite::Connection;
use super_ast::languages::go::rules::query::{
    params::param_query, signatures::signature_query, symbols::symbol_query,
};

#[test]
fn the_queries_read_one_snapshot_through_indexes() {
    use sea_query::{ExplainStatement, SqliteQueryBuilder};
    let conn = Connection::open_in_memory().unwrap();
    super_ast::ir::schema::create(&conn).unwrap();
    for (name, query) in [
        ("symbol", symbol_query(1)),
        ("signature", signature_query(1)),
        ("param", param_query(1)),
    ] {
        let plan = ExplainStatement::new()
            .statement(query)
            .query_plan()
            .to_string(SqliteQueryBuilder);
        let mut stmt = conn.prepare(&plan).unwrap();
        let details: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(3))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        let joined = details.join(" | ");
        assert!(!joined.contains("SCAN ir_symbol"), "{name}: {joined}");
    }
}
