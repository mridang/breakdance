//! Unit tests for `inherited`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::key::exact;
use crate::ir::rules::core::side::Side;
use rusqlite::Connection;

/// `C extends B extends A`, with `run` copied from `A` onto `C` and `own` declared on `C`.
fn side(links: &str, b_visibility: &str) -> Side {
    let conn = Connection::open_in_memory().unwrap();
    crate::ir::schema::create(&conn).unwrap();
    conn.execute_batch(&format!(
        r#"
INSERT INTO ir_snapshot (id, language, package, tool, schema_version)
    VALUES (1, 'python', 'p', 't', 1);
INSERT INTO ir_symbol (id, snapshot_id, kind, source_kind, visibility, source_visibility,
    parent_name, name, qualified_name, internal, deprecated, deprecation_for_removal)
VALUES
    (1, 1, 'Class', 'class', 'public', 'public', NULL, 'A', 'm.A', 0, 0, 0),
    (2, 1, 'Class', 'class', '{b_visibility}', '{b_visibility}', NULL, 'B', 'm.B', 0, 0, 0),
    (3, 1, 'Class', 'class', 'public', 'public', NULL, 'C', 'm.C', 0, 0, 0),
    (4, 1, 'Method', 'method', 'public', 'public', 'm.C', 'run', 'm.C.run', 0, 0, 0),
    (5, 1, 'Method', 'method', 'public', 'public', 'm.C', 'own', 'm.C.own', 0, 0, 0),
    (6, 1, 'Method', 'method', 'public', 'public', 'm.B', 'go', 'm.B.go', 0, 0, 0),
    (7, 1, 'Method', 'method', 'public', 'public', 'm.C', 'go', 'm.C.go', 0, 0, 0);
INSERT INTO ir_attribute (id, symbol_id, key, value)
    VALUES (1, 4, 'ext.inherited_from', '"m.A.run"'),
    (2, 6, 'ext.inherited_from', '"m.A#go"'),
    (3, 7, 'ext.inherited_from', '"m.B#go"');
INSERT INTO ir_type (id, text, origin, target_name) VALUES
    (1, 'm.A', 'internal', 'm.A'), (2, 'm.B', 'internal', 'm.B');
{links}"#
    ))
    .unwrap();
    Side::load(&conn, 1, exact).unwrap()
}

const B_EXTENDS_A: &str =
    "INSERT INTO ir_relation (symbol_id, position, kind, source_relation, type_id)
    VALUES (2, 0, NULL, 'extends', 1);";

const C_EXTENDS_B: &str =
    "INSERT INTO ir_relation (symbol_id, position, kind, source_relation, type_id)
    VALUES (3, 0, NULL, 'extends', 2);";

fn lost(after: &str, b_visibility: &str, member: &str) -> bool {
    let both = format!("{B_EXTENDS_A}{C_EXTENDS_B}");
    let change = Change::of(side(&both, b_visibility), side(after, b_visibility));
    change.lost_with_parent(change.base().get(member).unwrap())
}

#[test]
fn a_member_goes_with_the_parent_its_class_dropped() {
    assert!(lost(B_EXTENDS_A, "public", "m.C.run"));
}

#[test]
fn a_member_goes_with_the_parent_a_public_base_dropped() {
    assert!(lost(C_EXTENDS_B, "public", "m.C.run"));
}

#[test]
fn a_member_lost_through_a_private_base_is_not_told_by_a_parent_row() {
    assert!(!lost(C_EXTENDS_B, "private", "m.C.run"));
}

#[test]
fn a_member_of_a_kept_parent_is_removed_on_its_own() {
    let both = format!("{B_EXTENDS_A}{C_EXTENDS_B}");
    assert!(!lost(&both, "public", "m.C.run"));
}

#[test]
fn a_member_named_after_a_base_that_only_inherited_it_goes_with_that_bases_parent() {
    assert!(lost(C_EXTENDS_B, "public", "m.C.go"));
}

#[test]
fn a_member_the_class_declares_is_removed_on_its_own() {
    assert!(!lost("", "public", "m.C.own"));
}
