//! Unit tests for `side`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::key::exact;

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
    Side::load(&conn, 1, exact).unwrap()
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

#[test]
fn children_are_the_symbols_that_name_a_container_as_their_parent_in_load_order() {
    let side = Side::new(
        vec![
            symbol("c::Shape", "Shape"),
            child("c::Shape::area", "c::Shape"),
            child("c::Gone::x", "c::Gone"),
            child("c::Shape::name", "c::Shape"),
        ],
        HashSet::new(),
        HashMap::new(),
    );
    let names = |container| -> Vec<String> {
        let children = side.children(container);
        children.iter().map(|s| s.qualified().to_string()).collect()
    };
    assert_eq!(names("c::Shape"), ["c::Shape::area", "c::Shape::name"]);
    assert_eq!(names("c::Gone"), ["c::Gone::x"]);
    assert!(names("c::Shape::area").is_empty());
}

fn symbol(qualified: &str, name: &str) -> Symbol {
    Symbol::new(row(qualified, name), None, false, Vec::new())
}

fn row(qualified: &str, name: &str) -> SymbolRow {
    SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: name.into(),
        kind: None,
        source_kind: "trait".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    }
}

#[test]
fn has_name_matches_the_unqualified_name_only() {
    let side = Side::new(
        vec![symbol("c::seal::Sealed", "Sealed")],
        HashSet::new(),
        HashMap::new(),
    );
    assert!(side.has_name("Sealed"));
    assert!(!side.has_name("c::seal::Sealed"));
}

#[test]
fn a_side_finds_its_symbols_by_qualified_name() {
    let side = Side::new(
        vec![symbol("c::Shape", "Shape")],
        HashSet::from(["c::Shape".to_string()]),
        HashMap::new(),
    );
    assert!(side.declares("c::Shape"));
    assert!(side.is_public("c::Shape"));
    assert_eq!(side.get("c::Shape").map(Symbol::name), Some("Shape"));
}

fn child(qualified: &str, parent: &str) -> Symbol {
    let row = SymbolRow {
        parent_name: Some(parent.into()),
        ..row(qualified, "member")
    };
    Symbol::new(row, None, false, Vec::new())
}

#[test]
fn loaded_symbols_carry_their_supertypes_in_order_by_resolved_name() {
    let side = side();
    assert_eq!(side.get("B").unwrap().shape().supertypes_in_order(), ["A"]);
    assert_eq!(side.get("C").unwrap().shape().supertypes_in_order(), ["B"]);
    let run = side.get("B::run()").unwrap();
    assert!(run.shape().supertypes_in_order().is_empty());
}

/// Two overloads that share the qualified name `B::go()`, one public and one private, both
/// linked to the public class `B`.
const OVERLOADS: &str = "
INSERT INTO ir_symbol (id, snapshot_id, kind, source_kind, visibility, source_visibility,
    parent_id, parent_name, name, qualified_name, internal, deprecated, deprecation_for_removal)
VALUES
    (5, 1, 'Method', 'method', 'public', 'public', 3, 'B', 'go', 'B::go()', 0, 0, 0),
    (6, 1, 'Method', 'method', 'private', 'private', 3, 'B', 'go', 'B::go()', 0, 0, 0);
";

#[test]
fn loaded_symbols_are_marked_public_api_on_their_own_row() {
    let conn = Connection::open_in_memory().unwrap();
    crate::ir::schema::create(&conn).unwrap();
    conn.execute_batch(ROWS).unwrap();
    conn.execute_batch(OVERLOADS).unwrap();
    let side = Side::load(&conn, 1, exact).unwrap();
    let overloads: Vec<bool> = side
        .symbols()
        .iter()
        .filter(|s| s.qualified() == "B::go()")
        .map(Symbol::in_public_api)
        .collect();
    assert_eq!(overloads, [true, false]);
    assert!(side.get("B").unwrap().in_public_api());
    assert!(!side.get("B::run()").unwrap().in_public_api());
}

/// A symbol named `qualified` inside `parent`, with the given visibility.
fn nested(qualified: &str, parent: Option<&str>, visibility: &str) -> Symbol {
    let row = SymbolRow {
        visibility: Some(visibility.into()),
        parent_name: parent.map(String::from),
        ..row(qualified, qualified)
    };
    Symbol::new(row, None, false, Vec::new())
}

/// A side of these symbols, none of them in the public set.
fn side_of(symbols: Vec<Symbol>) -> Side {
    Side::new(symbols, HashSet::new(), HashMap::new())
}

#[test]
fn a_public_chain_needs_every_declared_parent_to_be_public() {
    let side = side_of(vec![
        nested("a", None, "public"),
        nested("a.b", Some("a"), "public"),
        nested("h", None, "private"),
        nested("h.b", Some("h"), "public"),
    ]);
    assert!(side.is_public_chain(side.get("a.b").unwrap()));
    assert!(!side.is_public_chain(side.get("h.b").unwrap()));
}

#[test]
fn a_parent_the_side_does_not_declare_counts_as_top_level() {
    let side = side_of(vec![nested("x.b", Some("x"), "public")]);
    assert!(side.is_public_chain(side.get("x.b").unwrap()));
}

#[test]
fn a_cycle_of_parents_is_not_public() {
    let side = side_of(vec![
        nested("p", Some("q"), "public"),
        nested("q", Some("p"), "public"),
    ]);
    assert!(!side.is_public_chain(side.get("p").unwrap()));
}

/// A symbol declared at `file` and `line` when they are given.
fn at(qualified: &str, file: Option<&str>, line: Option<i64>) -> Symbol {
    let row = SymbolRow {
        file: file.map(String::from),
        line,
        ..row(qualified, qualified)
    };
    Symbol::new(row, None, false, Vec::new())
}

#[test]
fn located_gives_the_file_and_line_or_only_the_file() {
    let side = side_of(vec![
        at("a", Some("a.rs"), Some(3)),
        at("b", Some("b.rs"), None),
        at("c", None, None),
    ]);
    assert_eq!(side.located("a"), Some(("a.rs".to_string(), Some(3))));
    assert_eq!(side.located("b"), Some(("b.rs".to_string(), None)));
    assert_eq!(side.located("c"), None);
    assert_eq!(side.located("missing"), None);
}

/// A public interface or struct with the given source kind, embedding the named interfaces.
fn embedding(qualified: &str, source_kind: &str, embedded: &[&str]) -> Symbol {
    let row = SymbolRow {
        source_kind: source_kind.into(),
        ..row(qualified, qualified)
    };
    let names = embedded.iter().map(|name| name.to_string()).collect();
    let shape = crate::ir::rules::core::shape::Shape::default().with_supertype_names(names);
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

/// A side whose interface `c` embeds `a` and declares no method, `a` declares `Size`, and the
/// structs `Sized` and `Plain` have `Size` and nothing.
fn embedded_side() -> Side {
    let symbols = vec![
        embedding("c", "interface", &["a", "gone"]),
        embedding("a", "interface", &[]),
        embedding("Sized", "struct", &[]),
        embedding("Plain", "struct", &[]),
    ];
    let method = |name: &str| (name.to_string(), BTreeSet::from(["Size".to_string()]));
    Side::new(
        symbols,
        HashSet::new(),
        HashMap::from([method("a"), method("Sized")]),
    )
}

#[test]
fn an_interface_requires_the_methods_of_the_interfaces_it_embeds() {
    let side = embedded_side();
    assert_eq!(
        side.interface_methods("c"),
        BTreeSet::from(["Size".to_string()])
    );
    assert!(side.implements("Sized", "c"));
    assert!(!side.implements("Plain", "c"));
}

#[test]
fn an_interface_with_no_methods_at_any_depth_is_satisfied_by_every_type() {
    let side = embedded_side();
    assert!(side.interface_methods("gone").is_empty());
    assert!(side.implements("Plain", "gone"));
}
