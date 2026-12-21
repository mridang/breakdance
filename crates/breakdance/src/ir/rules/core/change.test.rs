//! Unit tests for `change`, kept beside the code they check.

use super::*;
use crate::ir::rule::{Category, Origin, Placement, Severity};
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;
use std::collections::BTreeSet;

fn function(returns: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.Count".into(),
        name: "Count".into(),
        kind: None,
        source_kind: "function".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, Some(returns.map(String::from)), false, Vec::new())
}

fn method(modifiers: &[&str], params: &[(&str, &str)], type_params: &[(&str, &[&str])]) -> Symbol {
    let row = SymbolRow {
        id: 2,
        qualified: "pkg.Client#Send()".into(),
        name: "Send".into(),
        kind: Some("Method".into()),
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let params = params
        .iter()
        .zip(0..)
        .map(|((name, ty), i)| Param::new(i, name.to_string(), Some(ty.to_string())))
        .collect();
    let type_params = type_params
        .iter()
        .map(|(name, bounds)| {
            TypeParam::new(
                name.to_string(),
                bounds.iter().map(|b| b.to_string()).collect(),
            )
        })
        .collect();
    let shape = Shape::new(
        modifiers.iter().map(|m| m.to_string()).collect(),
        Default::default(),
        type_params,
        Default::default(),
    );
    Symbol::new(row, Some(None), false, params).with_shape(shape)
}

#[test]
fn a_modifier_is_gained_only_when_the_old_symbol_lacked_it() {
    let (plain, sealed) = (method(&[], &[], &[]), method(&["sealed"], &[], &[]));
    let gained = SymbolPair {
        old: &plain,
        new: &sealed,
    };
    let lost = SymbolPair {
        old: &sealed,
        new: &plain,
    };
    assert!(gained.gained_modifier("sealed"));
    assert!(!lost.gained_modifier("sealed"));
    assert!(lost.toggled_modifier("sealed"));
    assert!(!gained.toggled_modifier("static"));
}

#[test]
fn added_bounds_match_type_parameters_by_position_and_name() {
    let old = method(&[], &[], &[("T", &[])]);
    let bounded = method(&[], &[], &[("T", &["IComparable"])]);
    let renamed = method(&[], &[], &[("U", &["IComparable"])]);
    let more = method(&[], &[], &[("T", &["IComparable"]), ("U", &[])]);
    let bounds = |new: &Symbol| SymbolPair { old: &old, new }.added_bounds().len();
    assert_eq!(bounds(&bounded), 1);
    assert_eq!(bounds(&renamed), 0);
    assert_eq!(bounds(&more), 0);
}

#[test]
fn parameters_are_matched_by_name_from_either_side() {
    let old = method(&[], &[("to", "string"), ("cc", "string")], &[]);
    let new = method(&[], &[("body", "string"), ("to", "Address")], &[]);
    let pair = SymbolPair {
        old: &old,
        new: &new,
    };
    let from_old: Vec<_> = pair
        .params_from_old()
        .into_iter()
        .map(|(b, a)| (b.name(), a.map(Param::position)))
        .collect();
    assert_eq!(from_old, [("to", Some(1)), ("cc", None)]);
    let from_new: Vec<_> = pair
        .params_from_new()
        .into_iter()
        .map(|(b, a)| (b.map(Param::position), a.name()))
        .collect();
    assert_eq!(from_new, [(None, "body"), (Some(0), "to")]);
}

#[test]
fn return_types_differ_only_when_both_symbols_have_signatures() {
    let (int, long) = (function(Some("int")), function(Some("long")));
    let none = method(&[], &[], &[]);
    let changed = SymbolPair {
        old: &int,
        new: &long,
    };
    assert!(changed.returns_differ());
    let unchanged = SymbolPair {
        old: &int,
        new: &int,
    };
    assert!(!unchanged.returns_differ());
    let dropped = SymbolPair {
        old: &int,
        new: &none,
    };
    assert!(dropped.returns_differ());
}

fn declared(id: i64, qualified: &str, source_kind: &str, parent: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id,
        qualified: qualified.into(),
        name: qualified.rsplit("::").next().unwrap_or(qualified).into(),
        kind: None,
        source_kind: source_kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: id % 2 == 0,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: None,
        file: Some(format!("{qualified}.rs")),
        line: Some(id),
    };
    Symbol::new(row, None, false, Vec::new())
}

fn side(symbols: Vec<Symbol>) -> Side {
    let public = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

fn change() -> Change {
    let old = side(vec![
        declared(1, "c::Shape", "trait", None),
        declared(3, "c::Shape::area", "method", Some("c::Shape")),
        declared(5, "c::Kind", "enum", None),
    ]);
    let new = side(vec![
        declared(1, "c::Shape", "trait", None),
        declared(3, "c::Shape::area", "method", Some("c::Shape")),
        declared(7, "c::Shape::size", "method", Some("c::Shape")),
        declared(5, "c::Kind", "enum", None),
        declared(9, "c::Kind::B", "enum_case", Some("c::Kind")),
        declared(11, "c::Extra", "struct", None),
    ]);
    Change::of(old, new)
}

#[test]
fn pairs_keeps_the_public_pairs_whose_old_kind_is_listed() {
    let change = change();
    let names: Vec<&str> = change
        .pairs(&["trait", "enum"])
        .iter()
        .map(|pair| pair.new.qualified())
        .collect();
    assert_eq!(names, ["c::Shape", "c::Kind"]);
}

#[test]
fn added_lists_new_public_symbols_of_the_listed_kinds_only() {
    let change = change();
    let names: Vec<&str> = change
        .added(&["struct", "method"])
        .iter()
        .map(|s| s.qualified())
        .collect();
    assert_eq!(names, ["c::Shape::size", "c::Extra"]);
}

#[test]
fn added_members_are_new_children_of_a_listed_container() {
    let change = change();
    let members = change.added_members(&["trait"]);
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].symbol.qualified(), "c::Shape::size");
    assert_eq!(members[0].container.old.qualified(), "c::Shape");
}

#[test]
fn a_member_hit_names_the_container_and_is_located_at_the_member() {
    let spec = RuleSpec {
        id: "ENUM_VARIANT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "{symbol} gained {detail}",
    };
    let change = change();
    let finding = change.added_members(&["enum"])[0].hit().into_finding(&spec);
    assert_eq!(finding.symbol, "c::Kind");
    assert_eq!(
        finding.message,
        "c::Kind has a new enum member B. Code that matches or builds every member fails."
    );
    assert_eq!(finding.file.as_deref(), Some("c::Kind::B.rs"));
    assert_eq!(finding.line, Some(9));
}

fn shaped(id: i64, modifiers: &[&str], relations: &[(&str, &str)]) -> Symbol {
    let shape = Shape::new(
        modifiers
            .iter()
            .map(|m| m.to_string())
            .collect::<BTreeSet<_>>(),
        relations
            .iter()
            .map(|(word, ty)| (word.to_string(), ty.to_string()))
            .collect(),
        Vec::new(),
        Default::default(),
    );
    declared(id, "c::f", "function", None).with_shape(shape)
}

fn last_segment(text: &str) -> &str {
    text.rsplit("::").next().unwrap_or(text)
}

#[test]
fn a_pair_reads_deprecation_and_modifier_changes() {
    let old = shaped(1, &["unsafe", "extern \"C\""], &[]);
    let new = shaped(2, &["extern \"C\"", "const"], &[]);
    let pair = SymbolPair {
        old: &old,
        new: &new,
    };
    assert!(pair.newly_deprecated());
    assert!(pair.lost_modifier("unsafe"));
    assert!(!pair.lost_modifier("extern \"C\""));
    assert_eq!(pair.changed_modifiers(), ["unsafe", "const"]);
}

#[test]
fn relations_are_compared_by_the_key_they_give_in_position_order() {
    let old = shaped(
        1,
        &[],
        &[("extends", "std::fmt::Debug"), ("extends", "Clone")],
    );
    let new = shaped(
        2,
        &[],
        &[
            ("extends", "Send"),
            ("extends", "core::fmt::Debug"),
            ("extends", "Eq"),
            ("implements", "Copy"),
        ],
    );
    let pair = SymbolPair {
        old: &old,
        new: &new,
    };
    assert_eq!(
        pair.gained_relations("extends", last_segment),
        ["Send", "Eq"]
    );
    assert_eq!(pair.lost_relations("extends", last_segment), ["Clone"]);
    assert_eq!(pair.gained_relations("implements", last_segment), ["Copy"]);
}

#[test]
fn supertypes_are_lost_under_any_relation_sorted_and_once() {
    let old = shaped(
        1,
        &[],
        &[
            ("conforms", "Hashable"),
            ("conforms", "Codable"),
            ("inherits", "Zed"),
            ("conforms", "Hashable"),
            ("conforms", "Alpha"),
        ],
    );
    let new = shaped(2, &[], &[("conforms", "Codable"), ("extends", "Alpha")]);
    let pair = SymbolPair {
        old: &old,
        new: &new,
    };
    assert_eq!(
        pair.lost_supertypes().into_iter().collect::<Vec<_>>(),
        ["Hashable", "Zed"]
    );
}

#[test]
fn bounds_are_gained_by_type_parameter_name_in_sorted_order() {
    let old = method(&[], &[], &[("V", &["Equatable"]), ("T", &[])]);
    let new = method(
        &[],
        &[],
        &[
            ("T", &["Hashable", "Codable"]),
            ("U", &["X"]),
            ("V", &["Equatable", "Comparable"]),
        ],
    );
    let pair = SymbolPair {
        old: &old,
        new: &new,
    };
    assert_eq!(
        pair.gained_bounds_by_name(),
        [("T", "Codable"), ("T", "Hashable"), ("V", "Comparable")]
    );
}

#[test]
fn a_return_transition_keeps_the_two_types_apart() {
    let (int, long, none) = (
        function(Some("int")),
        function(Some("long")),
        function(None),
    );
    let pair = |old, new| SymbolPair { old, new };
    assert_eq!(pair(&int, &long).return_transition(), Some(("int", "long")));
    assert_eq!(
        pair(&int, &none).return_transition(),
        Some(("int", "(none)"))
    );
    assert_eq!(pair(&none, &int).return_transition(), None);
    assert_eq!(pair(&int, &int).return_transition(), None);
}

fn partly_public(symbols: Vec<Symbol>, public: &[&str]) -> Side {
    let public = public.iter().map(|name| name.to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

fn publication() -> Change {
    let old = partly_public(
        vec![
            declared(5, "c::b", "function", None),
            declared(1, "c::a", "function", None),
            declared(3, "c::hidden", "function", None),
            declared(7, "c::gone", "function", None),
            declared(9, "c::closed", "function", None),
        ],
        &["c::a", "c::b", "c::gone", "c::closed"],
    );
    let new = partly_public(
        vec![
            declared(1, "c::a", "function", None),
            declared(3, "c::hidden", "function", None),
            declared(5, "c::b", "function", None),
            declared(9, "c::closed", "function", None),
        ],
        &["c::a", "c::b", "c::hidden"],
    );
    Change::of(old, new)
}

#[test]
fn public_pairs_by_name_keep_symbols_public_on_both_sides_in_name_order() {
    let change = publication();
    let names: Vec<&str> = change
        .public_pairs_by_name()
        .iter()
        .map(|pair| pair.new.qualified())
        .collect();
    assert_eq!(names, ["c::a", "c::b"]);
}

#[test]
fn unpublished_symbols_are_gone_or_no_longer_public_in_name_order() {
    let change = publication();
    let names: Vec<&str> = change
        .unpublished_by_name()
        .iter()
        .map(|symbol| symbol.qualified())
        .collect();
    assert_eq!(names, ["c::closed", "c::gone"]);
}

/// A method inside `parent`, declared at `file` and `line` when they are given.
fn placed(qualified: &str, parent: Option<&str>, file: Option<&str>, line: Option<i64>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified.into(),
        kind: None,
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: None,
        file: file.map(String::from),
        line,
    };
    Symbol::new(row, None, false, Vec::new())
}

/// The change from `old` to `new`.
fn moved(old: Vec<Symbol>, new: Vec<Symbol>) -> Change {
    Change::of(side(old), side(new))
}

#[test]
fn a_symbol_the_new_snapshot_declares_with_a_location_is_placed_there() {
    let change = moved(
        vec![placed("m", None, Some("old.rs"), Some(1))],
        vec![placed("m", None, Some("new.rs"), Some(2))],
    );
    assert_eq!(
        change.locate("m"),
        Some(Placement::new("new.rs".into(), Some(2), Origin::Head))
    );
}

#[test]
fn a_removed_method_is_placed_at_its_own_line_in_the_old_snapshot() {
    let change = moved(
        vec![
            placed("C", None, Some("c.rs"), Some(1)),
            placed("C::m", Some("C"), Some("c.rs"), Some(5)),
        ],
        vec![placed("C", None, Some("c2.rs"), Some(3))],
    );
    assert_eq!(
        change.locate("C::m"),
        Some(Placement::new("c.rs".into(), Some(5), Origin::Base))
    );
}

#[test]
fn a_removed_symbol_keeps_its_own_old_location_below_ancestors_without_one() {
    let change = moved(
        vec![
            placed("mod", None, Some("mod.rs"), None),
            placed("mod::T", Some("mod"), None, None),
            placed("mod::T::m", Some("mod::T"), Some("t.rs"), Some(4)),
        ],
        vec![
            placed("mod", None, Some("mod.rs"), None),
            placed("mod::T", Some("mod"), None, None),
        ],
    );
    assert_eq!(
        change.locate("mod::T::m"),
        Some(Placement::new("t.rs".into(), Some(4), Origin::Base))
    );
}

#[test]
fn a_removed_symbol_with_a_location_is_placed_at_it() {
    let change = moved(
        vec![
            placed("C", None, None, None),
            placed("C::m", Some("C"), Some("c.rs"), Some(5)),
        ],
        vec![placed("C", None, None, None)],
    );
    assert_eq!(
        change.locate("C::m"),
        Some(Placement::new("c.rs".into(), Some(5), Origin::Base))
    );
}

#[test]
fn a_removed_symbol_without_a_location_is_placed_at_the_line_of_its_old_ancestor() {
    let change = moved(
        vec![
            placed("C", None, Some("c.rs"), Some(1)),
            placed("C::m", Some("C"), None, None),
        ],
        vec![placed("C", None, Some("new.rs"), Some(9))],
    );
    assert_eq!(
        change.locate("C::m"),
        Some(Placement::new("c.rs".into(), Some(1), Origin::Base).enclosing())
    );
}

#[test]
fn a_symbol_located_nowhere_has_no_location() {
    let change = moved(
        vec![placed("C::m", Some("C"), None, None)],
        vec![placed("C", None, None, None)],
    );
    assert_eq!(change.locate("C::m"), None);
    assert_eq!(change.locate("unknown"), None);
}

#[test]
fn a_cycle_of_parents_ends_the_ancestor_walk() {
    let change = moved(
        vec![placed("p", Some("q"), None, None)],
        vec![
            placed("p", Some("q"), None, None),
            placed("q", Some("p"), None, None),
        ],
    );
    assert_eq!(change.locate("p"), None);
}

#[test]
fn a_removed_symbol_with_no_old_location_is_never_placed_at_the_new_ancestor() {
    let change = moved(
        vec![placed("C::m", Some("C"), None, None)],
        vec![placed("C", None, Some("c.rs"), Some(3))],
    );
    assert_eq!(change.locate("C::m"), None);
}

#[test]
fn a_symbol_the_new_snapshot_declares_without_a_location_is_placed_at_its_new_ancestor() {
    let change = moved(
        vec![placed("C::m", Some("C"), Some("old.rs"), Some(9))],
        vec![
            placed("C", None, Some("c.rs"), Some(3)),
            placed("C::m", Some("C"), None, None),
        ],
    );
    assert_eq!(
        change.locate("C::m"),
        Some(Placement::new("c.rs".into(), Some(3), Origin::Head).enclosing())
    );
}

/// A symbol of the given kind, such as `Class`, inside `parent`.
fn kinded(
    qualified: &str,
    kind: &str,
    parent: Option<&str>,
    file: Option<&str>,
    line: Option<i64>,
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified.into(),
        kind: Some(kind.into()),
        source_kind: kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: None,
        file: file.map(String::from),
        line,
    };
    Symbol::new(row, None, false, Vec::new())
}

#[test]
fn a_file_without_a_line_takes_the_line_of_the_enclosing_type_in_that_file() {
    for kind in [
        "Class",
        "Interface",
        "Trait",
        "Protocol",
        "Struct",
        "Enum",
        "Union",
        "Mixin",
    ] {
        let change = moved(
            vec![],
            vec![
                kinded("T", kind, None, Some("t.rs"), Some(7)),
                kinded("T.x", "Field", Some("T"), Some("t.rs"), None),
            ],
        );
        assert_eq!(
            change.locate("T.x"),
            Some(Placement::new("t.rs".into(), Some(7), Origin::Head).enclosing()),
            "{kind}"
        );
    }
}

#[test]
fn a_file_without_a_line_climbs_past_a_variant_to_the_enum() {
    let change = moved(
        vec![],
        vec![
            kinded("E", "Enum", None, Some("e.rs"), Some(3)),
            kinded("E::V", "EnumMember", Some("E"), Some("e.rs"), None),
            kinded("E::V.x", "Field", Some("E::V"), Some("e.rs"), None),
        ],
    );
    assert_eq!(
        change.locate("E::V.x"),
        Some(Placement::new("e.rs".into(), Some(3), Origin::Head).enclosing())
    );
}

#[test]
fn a_file_without_a_line_does_not_take_the_line_of_a_module_or_package() {
    for kind in ["Package", "Module", "Namespace"] {
        let change = moved(
            vec![],
            vec![
                kinded("p", kind, None, Some("p.go"), Some(1)),
                kinded("p.C", "Constant", Some("p"), Some("p.go"), None),
            ],
        );
        assert_eq!(
            change.locate("p.C"),
            Some(Placement::new("p.go".into(), None, Origin::Head)),
            "{kind}"
        );
    }
}

#[test]
fn a_file_without_a_line_does_not_take_the_line_of_a_type_in_another_file() {
    let change = moved(
        vec![],
        vec![
            kinded("T", "Class", None, Some("t.rb"), Some(7)),
            kinded("T::A", "Constant", Some("T"), Some("a.rb"), None),
        ],
    );
    assert_eq!(
        change.locate("T::A"),
        Some(Placement::new("a.rb".into(), None, Origin::Head))
    );
}

#[test]
fn a_symbol_below_an_ancestor_with_only_a_file_is_placed_at_the_file() {
    let change = moved(
        vec![],
        vec![
            placed("C", None, Some("c.rs"), None),
            placed("C::m", Some("C"), None, None),
        ],
    );
    assert_eq!(
        change.locate("C::m"),
        Some(Placement::new("c.rs".into(), None, Origin::Head).enclosing())
    );
}

#[test]
fn a_removed_field_takes_the_line_its_type_had_in_the_old_snapshot() {
    let change = moved(
        vec![
            kinded("T", "Struct", None, Some("t.rs"), Some(7)),
            kinded("T.x", "Field", Some("T"), Some("t.rs"), None),
        ],
        vec![kinded("T", "Struct", None, Some("t.rs"), Some(40))],
    );
    assert_eq!(
        change.locate("T.x"),
        Some(Placement::new("t.rs".into(), Some(7), Origin::Base).enclosing())
    );
}

#[test]
fn a_removed_field_takes_no_line_from_a_type_that_has_one_only_in_the_new_snapshot() {
    let change = moved(
        vec![
            kinded("T", "Struct", None, Some("t.rs"), None),
            kinded("T.x", "Field", Some("T"), Some("t.rs"), None),
        ],
        vec![kinded("T", "Struct", None, Some("t.rs"), Some(40))],
    );
    assert_eq!(
        change.locate("T.x"),
        Some(Placement::new("t.rs".into(), None, Origin::Base))
    );
}

#[test]
fn a_removed_field_takes_no_line_from_an_old_type_in_another_file() {
    let change = moved(
        vec![
            kinded("T", "Struct", None, Some("t.rs"), Some(7)),
            kinded("T.x", "Field", Some("T"), Some("x.rs"), None),
        ],
        vec![kinded("T", "Struct", None, Some("x.rs"), Some(40))],
    );
    assert_eq!(
        change.locate("T.x"),
        Some(Placement::new("x.rs".into(), None, Origin::Base))
    );
}

#[test]
fn a_kept_field_takes_no_line_from_a_type_that_has_one_only_in_the_old_snapshot() {
    let symbols = |line| {
        vec![
            kinded("T", "Struct", None, Some("t.rs"), line),
            kinded("T.x", "Field", Some("T"), Some("t.rs"), None),
        ]
    };
    let change = moved(symbols(Some(7)), symbols(None));
    assert_eq!(
        change.locate("T.x"),
        Some(Placement::new("t.rs".into(), None, Origin::Head))
    );
}

#[test]
fn a_python_symbol_without_a_file_is_placed_at_its_class() {
    let change = Change {
        language: "python".into(),
        ..moved(
            vec![
                kinded("pkg.C", "Class", None, Some("pkg/c.py"), Some(12)),
                kinded("pkg.C.f", "Method", Some("pkg.C"), None, None),
            ],
            vec![],
        )
    };
    assert_eq!(
        change.locate("pkg.C.f"),
        Some(Placement::new("pkg/c.py".into(), Some(12), Origin::Base).enclosing())
    );
}

#[test]
fn a_dart_symbol_takes_the_package_its_id_names() {
    let change = Change {
        package: Some("second".into()),
        language: "dart".into(),
        ..moved(vec![], vec![])
    };
    assert_eq!(
        change.package("package:first/first.dart#f"),
        Some("first".to_string())
    );
    assert_eq!(change.package("odd"), Some("second".to_string()));
}

#[test]
fn a_python_symbol_is_never_placed_at_an_ancestor() {
    let change = Change {
        language: "python".into(),
        ..moved(
            vec![placed("pkg.f", Some("pkg"), None, None)],
            vec![
                placed("pkg", None, Some("pkg/__init__.py"), None),
                placed("pkg.f", Some("pkg"), None, None),
            ],
        )
    };
    assert_eq!(change.locate("pkg.f"), None);
}

#[test]
fn a_typescript_module_name_with_a_dot_is_not_split_into_a_namespace() {
    let side = || {
        side(vec![
            declared(1, "services/auth.service", "module", None),
            declared(
                2,
                "services/auth.service.default",
                "class",
                Some("services/auth.service"),
            ),
            declared(
                3,
                "services/auth.service.default.login",
                "method",
                Some("services/auth.service.default"),
            ),
        ])
    };
    let change = Change {
        language: "typescript".into(),
        ..Change::of(side(), side())
    };
    assert_eq!(
        change.namespace("services/auth.service.default.login"),
        None
    );
}
