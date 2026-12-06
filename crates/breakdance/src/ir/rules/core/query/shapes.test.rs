//! Unit tests for `shapes`, kept beside the code they check.

use super::*;
use sea_query::{ExplainStatement, SqliteQueryBuilder};

fn plan(conn: &Connection, statement: SelectStatement) -> String {
    let explain = ExplainStatement::new()
        .statement(statement)
        .query_plan()
        .to_string(SqliteQueryBuilder);
    let details: Vec<String> = conn
        .prepare(&explain)
        .unwrap()
        .query_map([], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    details.join(" | ")
}

#[test]
fn no_shape_query_scans_the_symbols_of_every_snapshot() {
    let conn = Connection::open_in_memory().unwrap();
    crate::ir::schema::create(&conn).unwrap();
    for statement in ShapeQuery::new(1).statements() {
        let plan = plan(&conn, statement);
        assert!(!plan.contains("SCAN ir_symbol"), "{plan}");
    }
}

#[test]
fn modifiers_relations_and_attributes_are_found_through_the_snapshot_index() {
    let conn = Connection::open_in_memory().unwrap();
    crate::ir::schema::create(&conn).unwrap();
    let [modifiers, relations, _, _, attributes] = ShapeQuery::new(1).statements();
    for statement in [modifiers, relations, attributes] {
        let plan = plan(&conn, statement);
        assert!(plan.contains("ir_symbol_snapshot"), "{plan}");
        assert!(!plan.contains("SCAN"), "{plan}");
    }
}

#[test]
fn a_snapshot_without_shapes_reads_as_empty() {
    let conn = Connection::open_in_memory().unwrap();
    crate::ir::schema::create(&conn).unwrap();
    assert!(ShapeQuery::new(1).by_symbol(&conn).unwrap().is_empty());
}
