//! Unit tests for `coverage`, kept beside the code they check.

use super::*;
use crate::ir::load::load;
use crate::ir::rule::SnapshotPair;
use crate::model::{
    Kind, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype, Symbol, TypeParam, TypeRef,
    Visibility,
};
use rusqlite::Connection;
use serde_json::json;

fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
    Snapshot {
        schema_version: crate::model::SCHEMA_VERSION,
        language: "typescript".into(),
        package: "demo".into(),
        source: SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

/// A public symbol under `parent`, with the id the adapter gives it.
fn public(id: &str, kind: Kind, parent: Option<&str>, name: &str) -> Symbol {
    let mut s = Symbol::new(id, kind, name);
    s.parent = parent.map(String::from);
    s.visibility = Visibility::Public;
    s
}

/// A callable with the given return type and parameters, each `(name, type)`.
fn callable(id: &str, returns: &str, params: &[(&str, &str)]) -> Symbol {
    let name = id.split('(').next().unwrap_or(id);
    let mut s = public(id, Kind::Function, None, name);
    s.signature = Some(Signature {
        params: params
            .iter()
            .map(|(name, ty)| Param {
                name: name.to_string(),
                kind: ParamKind::Positional,
                ty: Some(TypeRef::text(*ty)),
                optional: false,
                default: None,
            })
            .collect(),
        returns: Some(TypeRef::text(returns)),
        throws: vec![],
    });
    s
}

/// The change between the two snapshots, as the rules read it.
fn change(old: Vec<Symbol>, new: Vec<Symbol>) -> Change {
    let mut conn = Connection::open_in_memory().unwrap();
    let old = load(&mut conn, &snapshot(old)).unwrap();
    let new = load(&mut conn, &snapshot(new)).unwrap();
    Change::load(&conn, SnapshotPair { old, new }).unwrap()
}

/// Whether each field change between the old and new symbol `id` is safe, by field.
fn safety(old: Vec<Symbol>, new: Vec<Symbol>, id: &str) -> Vec<(Field, bool)> {
    let change = change(old, new);
    let pair = SymbolPair {
        old: named(change.base().symbols(), id),
        new: named(change.head().symbols(), id),
    };
    let fields = FieldChange::between(pair.old, pair.new);
    fields
        .iter()
        .map(|field| (field.field().clone(), TypeScriptCoverage::safe(field, pair)))
        .collect()
}

/// The loaded symbol with the qualified name `id`.
fn named<'a>(
    symbols: &'a [crate::ir::rules::core::symbol::Symbol],
    id: &str,
) -> &'a crate::ir::rules::core::symbol::Symbol {
    symbols.iter().find(|s| s.qualified() == id).unwrap()
}

#[test]
fn an_overload_whose_parameters_changed_is_paired_with_itself() {
    let old = vec![callable("run(string)", "void", &[("text", "string")])];
    let new = vec![callable("run(number)", "void", &[("text", "number")])];
    let change = change(old, new);
    assert_eq!(TypeScriptCoverage::pairs(&change).len(), 1);
    assert!(TypeScriptCoverage::removed(&change).is_empty());
}

#[test]
fn a_member_with_nothing_at_its_path_is_removed() {
    let class = public("Store", Kind::Class, None, "Store");
    let get = public("Store.get(string)", Kind::Method, Some("Store"), "get");
    let change = change(vec![class.clone(), get], vec![class]);
    let removed = TypeScriptCoverage::removed(&change);
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].qualified(), "Store.get(string)");
}

#[test]
fn a_return_type_that_narrows_through_a_named_alias_is_safe() {
    let old = callable("analyze()", "Promise<string | null>", &[]);
    let mut new = callable("analyze()", "Promise<ReleaseType | null>", &[]);
    new.ext.insert(
        "type_alias.ReleaseType".into(),
        json!("\"major\" | \"minor\" | \"patch\""),
    );
    let verdicts = safety(vec![old], vec![new], "analyze()");
    assert_eq!(verdicts, vec![(Field::Returns, true)]);
}

#[test]
fn a_return_type_that_widens_is_not_safe() {
    let old = callable("analyze()", "string", &[]);
    let new = callable("analyze()", "string | undefined", &[]);
    let verdicts = safety(vec![old], vec![new], "analyze()");
    assert_eq!(verdicts, vec![(Field::Returns, false)]);
}

#[test]
fn a_return_of_void_promise_to_boolean_promise_is_not_safe() {
    let old = callable("save()", "Promise<void>", &[]);
    let new = callable("save()", "Promise<boolean>", &[]);
    let verdicts = safety(vec![old], vec![new], "save()");
    assert_eq!(verdicts, vec![(Field::Returns, false)]);
}

#[test]
fn a_parameter_widened_to_a_wider_type_is_safe() {
    let old = callable("send(a)", "void", &[("mode", "\"a\" | \"b\"")]);
    let new = callable("send(a)", "void", &[("mode", "string")]);
    let verdicts = safety(vec![old], vec![new], "send(a)");
    assert_eq!(verdicts, vec![(Field::ParamType(0), true)]);
}

#[test]
fn a_parameter_narrowed_from_boolean_to_true_is_not_safe() {
    let old = callable("run()", "void", &[("dry", "boolean")]);
    let new = callable("run()", "void", &[("dry", "true")]);
    let verdicts = safety(vec![old], vec![new], "run()");
    assert_eq!(verdicts, vec![(Field::ParamType(0), false)]);
}

#[test]
fn a_value_recorded_on_one_side_only_is_safe() {
    let mut old = public("LIMIT", Kind::Constant, None, "LIMIT");
    old.value = None;
    let mut new = public("LIMIT", Kind::Constant, None, "LIMIT");
    new.value = Some("3".into());
    let verdicts = safety(vec![old], vec![new], "LIMIT");
    assert_eq!(verdicts, vec![(Field::Value, true)]);
}

#[test]
fn a_class_that_becomes_an_interface_is_not_safe() {
    let old = public("Client", Kind::Class, None, "Client");
    let new = public("Client", Kind::Interface, None, "Client");
    let verdicts = safety(vec![old], vec![new], "Client");
    assert_eq!(verdicts, vec![(Field::Kind, false)]);
}

#[test]
fn a_member_is_known_by_the_path_the_named_rules_report() {
    let class = public("Config", Kind::Interface, None, "Config");
    let tags = public("Config#tags", Kind::Property, Some("Config"), "tags");
    let call = callable("run(string)", "void", &[("text", "string")]);
    let change = change(vec![class, tags, call], Vec::new());
    let names = |id: &str| TypeScriptCoverage::names(named(change.base().symbols(), id));
    assert_eq!(names("Config#tags"), vec!["Config#tags", "Config.tags"]);
    assert_eq!(names("run(string)"), vec!["run(string)", "run"]);
}

/// An interface with the type parameters given as `(name, bounds, default)`.
fn generic(params: &[(&str, &[&str], Option<&str>)]) -> Symbol {
    let mut s = public("Box", Kind::Interface, None, "Box");
    s.type_params = params
        .iter()
        .map(|(name, bounds, default)| TypeParam {
            name: name.to_string(),
            bounds: bounds.iter().map(|b| TypeRef::text(*b)).collect(),
            variance: None,
            default: default.map(TypeRef::text),
        })
        .collect();
    s
}

#[test]
fn a_bound_added_to_a_type_parameter_is_not_safe() {
    let old = generic(&[("T", &[], None)]);
    let new = generic(&[("T", &["object"], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}

#[test]
fn a_bound_removed_from_a_type_parameter_is_safe() {
    let old = generic(&[("T", &["object"], None)]);
    let new = generic(&[("T", &[], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, true)]);
}

#[test]
fn a_type_parameter_added_at_the_end_with_a_default_is_safe() {
    let old = generic(&[("T", &[], None)]);
    let new = generic(&[("T", &[], None), ("U", &[], Some("string"))]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, true)]);
}

#[test]
fn a_type_parameter_added_without_a_default_is_not_safe() {
    let old = generic(&[("T", &[], None)]);
    let new = generic(&[("T", &[], None), ("U", &[], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}

#[test]
fn a_removed_implements_relation_of_a_class_is_safe() {
    let mut old = public("Store", Kind::Class, None, "Store");
    old.supertypes = vec![Supertype {
        relation: "implements".into(),
        ty: TypeRef::text("Labelled"),
    }];
    let new = public("Store", Kind::Class, None, "Store");
    let verdicts = safety(vec![old], vec![new], "Store");
    assert_eq!(verdicts, vec![(Field::SupertypeRemoved, true)]);
}

#[test]
fn a_removed_extends_relation_of_a_class_is_not_safe() {
    let mut old = public("Store", Kind::Class, None, "Store");
    old.supertypes = vec![Supertype {
        relation: "extends".into(),
        ty: TypeRef::text("Base"),
    }];
    let new = public("Store", Kind::Class, None, "Store");
    let verdicts = safety(vec![old], vec![new], "Store");
    assert_eq!(verdicts, vec![(Field::SupertypeRemoved, false)]);
}

#[test]
fn a_property_retyped_with_an_alias_of_its_old_type_is_safe() {
    let property = |ty: &str| {
        let mut s = public("Store.mode", Kind::Property, Some("Store"), "mode");
        s.ty = Some(TypeRef::text(ty));
        s
    };
    let old = property("\"copy\" | \"move\"");
    let mut new = property("ServeStaticMode");
    new.ext.insert(
        "type_alias.ServeStaticMode".into(),
        json!("\"copy\" | \"move\""),
    );
    let verdicts = safety(vec![old], vec![new], "Store.mode");
    assert_eq!(verdicts, vec![(Field::Type, true)]);
}

#[test]
fn a_type_parameter_default_removed_is_not_safe() {
    let old = generic(&[("T", &[], None), ("C", &[], Some("string"))]);
    let new = generic(&[("T", &[], None), ("C", &[], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}

#[test]
fn a_type_parameter_renamed_is_safe() {
    let old = generic(&[("T", &[], None)]);
    let new = generic(&[("Item", &[], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, true)]);
}

#[test]
fn a_type_parameter_renamed_with_a_bound_gained_is_not_safe() {
    let old = generic(&[("T", &[], None)]);
    let new = generic(&[("Item", &["object"], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}

#[test]
fn a_type_parameter_renamed_whose_default_changed_is_not_safe() {
    let old = generic(&[("T", &[], Some("string"))]);
    let new = generic(&[("Item", &[], Some("number"))]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}

#[test]
fn type_parameters_swapped_in_place_are_not_safe() {
    let old = generic(&[("A", &[], None), ("B", &[], None)]);
    let new = generic(&[("B", &[], None), ("A", &[], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}

#[test]
fn a_bound_loosened_to_a_wider_type_is_safe() {
    let old = generic(&[("T", &["\"a\" | \"b\""], None)]);
    let new = generic(&[("T", &["string"], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, true)]);
}

#[test]
fn a_bound_tightened_to_a_narrower_type_is_not_safe() {
    let old = generic(&[("T", &["string"], None)]);
    let new = generic(&[("T", &["\"a\" | \"b\""], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}

#[test]
fn a_bound_changed_to_an_unrelated_type_is_not_safe() {
    let old = generic(&[("T", &["string"], None)]);
    let new = generic(&[("T", &["number"], None)]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}

#[test]
fn a_property_whose_object_type_gains_an_optional_member_is_safe() {
    let property = |ty: &str| {
        let mut s = public("Config.nested", Kind::Property, Some("Config"), "nested");
        s.ty = Some(TypeRef::text(ty));
        s
    };
    let verdicts = safety(
        vec![property("{ x: number }")],
        vec![property("{ x: number; y?: number }")],
        "Config.nested",
    );
    assert_eq!(verdicts, vec![(Field::Type, true)]);
    let verdicts = safety(
        vec![property("{ x: number; y?: number }")],
        vec![property("{ x: number }")],
        "Config.nested",
    );
    assert_eq!(verdicts, vec![(Field::Type, false)]);
}

#[test]
fn a_default_added_to_an_existing_type_parameter_is_safe() {
    let old = generic(&[("T", &[], None)]);
    let new = generic(&[("T", &[], Some("string"))]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, true)]);
}

#[test]
fn a_default_added_beside_a_bound_gained_is_not_safe() {
    let old = generic(&[("T", &[], None)]);
    let new = generic(&[("T", &["object"], Some("string"))]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}

#[test]
fn a_type_parameter_default_changed_is_not_safe() {
    let old = generic(&[("T", &[], Some("string"))]);
    let new = generic(&[("T", &[], Some("number"))]);
    let verdicts = safety(vec![old], vec![new], "Box");
    assert_eq!(verdicts, vec![(Field::TypeParams, false)]);
}
