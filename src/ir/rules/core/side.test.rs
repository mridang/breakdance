//! Unit tests for `side`, kept beside the code they check.

use super::*;

/// One snapshot with the chain `C extends B extends A extends C`, where `B` names `A` through a
/// written text `x` that resolves to `A`, and a method `B::run()`.
const ROWS: &str = "
INSERT INTO ir_snapshot (id, language, package, tool, schema_version)
    VALUES (1, 'php', 'p', 't', 1);
INSERT INTO ir_symbol (id, snapshot_id, kind, source_kind, visibility, source_visibility,
    parent_name, name, qualified_name, internal, deprecated, deprecation_for_removal)
VALUES
    (1, 1, 'Class', 'class', 'public', 'public', NULL, 'C', 'C', 0, 0, 0),
    (2, 1, 'Class', 'class', 'public', 'public', NULL, 'A', 'A', 0, 0, 0),
    (3, 1, 'Class', 'class', 'public', 'public', NULL, 'B', 'B', 0, 0, 0),
    (4, 1, 'Method', 'method', 'public', 'public', 'B', 'run', 'B::run()', 0, 0, 0);
INSERT INTO ir_type (id, text, origin, target_name) VALUES
    (1, 'B', 'internal', NULL), (2, 'x', 'internal', 'A'), (3, 'C', 'internal', 'C');
INSERT INTO ir_relation (symbol_id, position, kind, source_relation, type_id) VALUES
    (1, 0, NULL, 'extends', 1), (3, 0, NULL, 'extends', 2), (2, 0, NULL, 'extends', 3);
";

fn side() -> Side {
    let conn = Connection::open_in_memory().unwrap();
    crate::ir::schema::create(&conn).unwrap();
    conn.execute_batch(ROWS).unwrap();
    Side::load(&conn, 1).unwrap()
}

#[test]
fn ancestors_follow_resolved_names_through_every_level_and_stop_at_a_cycle() {
    let ancestors: Vec<String> = side().ancestors("C").into_iter().collect();
    assert_eq!(ancestors, ["A", "B", "C"]);
}

#[test]
fn a_symbol_without_supertypes_has_no_ancestors() {
    assert!(side().ancestors("B::run()").is_empty());
}

#[test]
fn parent_of_finds_the_containing_symbol() {
    let side = side();
    let method = side.get("B::run()").unwrap();
    assert_eq!(side.parent_of(method).map(Symbol::qualified), Some("B"));
    assert!(side.parent_of(side.get("B").unwrap()).is_none());
}
