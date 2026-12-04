//! Unit tests for `change`, kept beside the code they check.

use super::*;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::spec::RuleSpec;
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
    let pair = SymbolPair {
        old: &old,
        new: &renamed,
    };
    assert!(pair.type_param_names_changed());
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

fn return_change(before: Option<&str>, after: Option<&str>) -> Option<String> {
    let (old, new) = (function(before), function(after));
    SymbolPair {
        old: &old,
        new: &new,
    }
    .return_change()
}

#[test]
fn an_unchanged_return_type_is_not_a_change() {
    assert_eq!(return_change(Some("int"), Some("int")), None);
}

#[test]
fn a_changed_return_type_is_shown_as_old_to_new() {
    assert_eq!(
        return_change(Some("int"), Some("int64")),
        Some("int -> int64".to_string())
    );
}

#[test]
fn a_dropped_return_type_is_shown_as_none() {
    assert_eq!(
        return_change(Some("int"), None),
        Some("int -> (none)".to_string())
    );
}

#[test]
fn a_symbol_that_never_returned_anything_is_not_a_change() {
    assert_eq!(return_change(None, Some("int")), None);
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
    Change { old, new }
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
        message: "{symbol} gained {detail}",
    };
    let change = change();
    let finding = change.added_members(&["enum"])[0].hit().into_finding(&spec);
    assert_eq!(finding.symbol, "c::Kind");
    assert_eq!(finding.message, "c::Kind gained B");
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
