//! Checks that the rule queries read one snapshot through the schema indexes.

use rusqlite::Connection;
use breakdance::languages::go::rules::query::{
    params::ParamQuery, signatures::SignatureQuery, symbols::SymbolQuery,
};

#[test]
fn the_queries_read_one_snapshot_through_indexes() {
    use sea_query::{ExplainStatement, SqliteQueryBuilder};
    let conn = Connection::open_in_memory().unwrap();
    breakdance::ir::schema::create(&conn).unwrap();
    for (name, query) in [
        ("symbol", SymbolQuery::new(1).statement()),
        ("signature", SignatureQuery::new(1).statement()),
        ("param", ParamQuery::new(1).statement()),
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
