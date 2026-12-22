//! Unit tests for `coverage`, kept beside the code they check.

use super::*;
use crate::ir::load::load;
use crate::ir::rule::SnapshotPair;
use crate::ir::rules::core::change::Change;
use crate::model::{
    Kind, Param, ParamKind, Signature, Snapshot, SourceInfo, Symbol, TypeRef, Visibility,
};
use rusqlite::Connection;

fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
    Snapshot {
        schema_version: crate::model::SCHEMA_VERSION,
        language: "python".into(),
        package: "pkg".into(),
        source: SourceInfo {
            tool: "mkdocstrings-python (html)".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

/// A public function with the given parameters, each `(name, kind, optional)`.
fn function(params: &[(&str, ParamKind, bool)]) -> Symbol {
    let mut s = Symbol::new("pkg.a", Kind::Function, "a");
    s.visibility = Visibility::Public;
    s.signature = Some(Signature {
        params: params
            .iter()
            .map(|(name, kind, optional)| Param {
                name: name.to_string(),
                kind: *kind,
                ty: Some(TypeRef::text("int")),
                optional: *optional,
                default: None,
            })
            .collect(),
        returns: Some(TypeRef::text("None")),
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

/// Whether the passing of the parameter at position 0 is safe, when the function `a` changes from
/// `old` to `new`.
fn passing_is_safe(old: Symbol, new: Symbol) -> bool {
    let change = change(vec![old], vec![new]);
    let pair = SymbolPair {
        old: named(change.base().symbols()),
        new: named(change.head().symbols()),
    };
    let field = FieldChange::between(pair.old, pair.new)
        .into_iter()
        .find(|field| field.field() == &Field::ParamPassing(0))
        .expect("the passing of parameter 1 changed");
    Python::safe(&field, pair)
}

/// A public function `pkg.a` that takes one required positional parameter and returns `returns`.
fn returning(returns: Option<&str>) -> Symbol {
    let mut s = function(&[("x", ParamKind::Positional, false)]);
    s.signature.as_mut().unwrap().returns = returns.map(TypeRef::text);
    s
}

/// Whether the return type of `pkg.a` is safe, when it changes from `old` to `new`.
fn returns_is_safe(old: Symbol, new: Symbol) -> bool {
    let change = change(vec![old], vec![new]);
    let pair = SymbolPair {
        old: named(change.base().symbols()),
        new: named(change.head().symbols()),
    };
    let field = FieldChange::between(pair.old, pair.new)
        .into_iter()
        .find(|field| field.field() == &Field::Returns)
        .expect("the return type changed");
    Python::safe(&field, pair)
}

/// A public function `pkg.a` with one required positional parameter `x` of the type `ty`.
fn typed(ty: &str) -> Symbol {
    let mut s = function(&[("x", ParamKind::Positional, false)]);
    s.signature.as_mut().unwrap().params[0].ty = Some(TypeRef::text(ty));
    s
}

/// Whether the type of parameter 1 of `pkg.a` is safe, when it changes from `old` to `new`.
fn param_type_is_safe(old: Symbol, new: Symbol) -> bool {
    let change = change(vec![old], vec![new]);
    let pair = SymbolPair {
        old: named(change.base().symbols()),
        new: named(change.head().symbols()),
    };
    let field = FieldChange::between(pair.old, pair.new)
        .into_iter()
        .find(|field| field.field() == &Field::ParamType(0))
        .expect("the type of parameter 1 changed");
    Python::safe(&field, pair)
}

/// A public field `pkg.a` with the given default value, if any.
fn field_with(value: Option<&str>) -> Symbol {
    let mut s = Symbol::new("pkg.a", Kind::Field, "a");
    s.visibility = Visibility::Public;
    s.value = value.map(String::from);
    s
}

/// Whether the value of the field `pkg.a` is safe, when it changes from `old` to `new`.
fn value_is_safe(old: Option<&str>, new: Option<&str>) -> bool {
    let change = change(vec![field_with(old)], vec![field_with(new)]);
    let pair = SymbolPair {
        old: named(change.base().symbols()),
        new: named(change.head().symbols()),
    };
    let field = FieldChange::between(pair.old, pair.new)
        .into_iter()
        .find(|field| field.field() == &Field::Value)
        .expect("the value of the field changed");
    Python::safe(&field, pair)
}

/// The loaded function `pkg.a`.
fn named(
    symbols: &[crate::ir::rules::core::symbol::Symbol],
) -> &crate::ir::rules::core::symbol::Symbol {
    symbols.iter().find(|s| s.qualified() == "pkg.a").unwrap()
}

#[test]
fn a_parameter_type_that_widens_to_a_union_of_the_old_type_is_safe() {
    assert!(param_type_is_safe(typed("str"), typed("Union[str, bytes]")));
}

#[test]
fn a_parameter_type_that_narrows_from_a_union_is_not_safe() {
    assert!(!param_type_is_safe(
        typed("Union[str, bytes]"),
        typed("str")
    ));
}

#[test]
fn a_field_that_gains_a_default_is_safe() {
    assert!(value_is_safe(None, Some("''")));
}

#[test]
fn a_field_whose_default_changes_is_not_safe() {
    assert!(!value_is_safe(Some("1"), Some("2")));
}

#[test]
fn a_field_that_loses_its_default_is_not_safe() {
    assert!(!value_is_safe(Some("''"), None));
}

#[test]
fn a_positional_only_parameter_that_becomes_var_positional_is_safe() {
    let old = function(&[("x", ParamKind::PositionalOnly, false)]);
    let new = function(&[("x", ParamKind::Variadic, true)]);
    assert!(passing_is_safe(old, new));
}

#[test]
fn a_positional_parameter_that_becomes_var_positional_is_safe_only_beside_var_keyword() {
    let old = function(&[("x", ParamKind::Positional, false)]);
    let alone = function(&[("x", ParamKind::Variadic, true)]);
    assert!(!passing_is_safe(old.clone(), alone));
    let beside = function(&[
        ("x", ParamKind::Variadic, true),
        ("y", ParamKind::KeywordVariadic, true),
    ]);
    assert!(passing_is_safe(old, beside));
}

#[test]
fn a_keyword_only_parameter_that_becomes_var_keyword_is_safe() {
    let old = function(&[("x", ParamKind::KeywordOnly, false)]);
    let new = function(&[("x", ParamKind::KeywordVariadic, true)]);
    assert!(passing_is_safe(old, new));
}

#[test]
fn a_positional_only_parameter_that_becomes_keyword_only_is_not_safe() {
    let old = function(&[("x", ParamKind::PositionalOnly, false)]);
    let new = function(&[("x", ParamKind::KeywordOnly, false)]);
    assert!(!passing_is_safe(old, new));
}

#[test]
fn an_optional_parameter_that_becomes_required_is_not_safe() {
    let old = function(&[("x", ParamKind::Positional, true)]);
    let new = function(&[("x", ParamKind::Positional, false)]);
    assert!(!passing_is_safe(old, new));
}

#[test]
fn a_required_parameter_that_becomes_optional_is_safe() {
    let old = function(&[("x", ParamKind::Positional, false)]);
    let new = function(&[("x", ParamKind::Positional, true)]);
    assert!(passing_is_safe(old, new));
}

#[test]
fn a_return_annotation_that_appears_where_there_was_none_is_safe() {
    assert!(returns_is_safe(returning(None), returning(Some("int"))));
}

#[test]
fn a_return_annotation_that_narrows_is_safe() {
    let old = returning(Some("int | None"));
    assert!(returns_is_safe(old, returning(Some("int"))));
}

#[test]
fn a_parameter_annotation_that_appears_where_there_was_none_is_safe() {
    let mut old = typed("int");
    old.signature.as_mut().unwrap().params[0].ty = None;
    assert!(param_type_is_safe(old, typed("int")));
}

#[test]
fn a_return_annotation_that_narrows_a_union_is_safe() {
    let old = returning(Some("Union[int, str]"));
    assert!(returns_is_safe(old, returning(Some("int"))));
}

#[test]
fn a_return_annotation_that_widens_a_union_is_not_safe() {
    let new = returning(Some("Union[int, str]"));
    assert!(!returns_is_safe(returning(Some("int")), new));
}

#[test]
fn a_return_annotation_that_disappears_is_not_safe() {
    assert!(!returns_is_safe(returning(Some("int")), returning(None)));
}

#[test]
fn a_return_annotation_that_changes_to_another_type_is_not_safe() {
    let old = returning(Some("int"));
    assert!(!returns_is_safe(old, returning(Some("str"))));
}

#[test]
fn a_type_change_that_comes_with_a_kind_change_is_safe() {
    let old = field_with(None);
    let mut new = function(&[("x", ParamKind::Positional, false)]);
    new.signature = None;
    new.kind = Kind::Property;
    new.ty = Some(TypeRef::text("int"));
    let change = change(vec![old], vec![new]);
    let pair = SymbolPair {
        old: named(change.base().symbols()),
        new: named(change.head().symbols()),
    };
    let field = FieldChange::between(pair.old, pair.new)
        .into_iter()
        .find(|field| field.field() == &Field::Type)
        .expect("the type changed");
    assert!(Python::safe(&field, pair));
}

#[test]
fn an_added_overload_is_safe_and_a_removed_one_is_not() {
    let overloaded = |texts: &[&str]| {
        let mut s = function(&[("x", ParamKind::Positional, false)]);
        s.modifiers = texts.iter().map(|t| format!("overload {t}")).collect();
        s
    };
    let find = |old: Symbol, new: Symbol, added: bool| {
        let change = change(vec![old], vec![new]);
        let pair = SymbolPair {
            old: named(change.base().symbols()),
            new: named(change.head().symbols()),
        };
        let field = FieldChange::between(pair.old, pair.new)
            .into_iter()
            .find(|field| {
                field.field()
                    == if added {
                        &Field::ModifierAdded
                    } else {
                        &Field::ModifierRemoved
                    }
            })
            .expect("a modifier changed");
        Python::safe(&field, pair)
    };
    assert!(find(
        overloaded(&["f(int)"]),
        overloaded(&["f(int)", "f(str)"]),
        true
    ));
    assert!(!find(
        overloaded(&["f(int)", "f(str)"]),
        overloaded(&["f(int)"]),
        false
    ));
}

/// Whether the safe-change check of the complete comparison accepts the `field` change of the
/// pair `pkg.a`, whose classes are `classes` on both sides.
fn safe_in_a_family(field: Field, old: Symbol, new: Symbol, classes: Vec<Symbol>) -> bool {
    let mut package = Symbol::new("pkg", Kind::Package, "pkg");
    package.visibility = Visibility::Public;
    let both = |mut symbol: Symbol| {
        symbol.parent = Some("pkg".into());
        [vec![package.clone()], classes.clone(), vec![symbol]].concat()
    };
    let change = change(both(old), both(new));
    let pair = SymbolPair {
        old: change.base().get("pkg.a").unwrap(),
        new: change.head().get("pkg.a").unwrap(),
    };
    let changed = FieldChange::between(pair.old, pair.new)
        .into_iter()
        .find(|c| c.field() == &field)
        .expect("the field changed");
    Python::safe_in(&changed, pair, &change)
}

/// A public class `pkg.<name>` that extends each of `bases`.
fn extending(name: &str, bases: &[&str]) -> Symbol {
    let mut s = Symbol::new(format!("pkg.{name}"), Kind::Class, name);
    s.visibility = Visibility::Public;
    s.parent = Some("pkg".into());
    s.supertypes = bases
        .iter()
        .map(|text| crate::model::Supertype {
            relation: "extends".into(),
            ty: TypeRef::text(*text),
        })
        .collect();
    s
}

#[test]
fn a_return_annotation_that_narrows_to_a_subclass_is_safe() {
    assert!(safe_in_a_family(
        Field::Returns,
        returning(Some("int")),
        returning(Some("bool")),
        vec![]
    ));
    let family = vec![extending("Parent", &[]), extending("Child", &["Parent"])];
    assert!(safe_in_a_family(
        Field::Returns,
        returning(Some("Parent")),
        returning(Some("Child")),
        family.clone()
    ));
    assert!(!safe_in_a_family(
        Field::Returns,
        returning(Some("Child")),
        returning(Some("Parent")),
        family
    ));
}

#[test]
fn a_parameter_annotation_that_widens_to_a_superclass_or_any_is_safe() {
    let param_as = |ty: &str| {
        let mut s = typed("int");
        s.signature.as_mut().unwrap().params[0].ty = Some(TypeRef::text(ty));
        s
    };
    let family = vec![extending("Parent", &[]), extending("Child", &["Parent"])];
    assert!(safe_in_a_family(
        Field::ParamType(0),
        param_as("Child"),
        param_as("Parent"),
        family.clone()
    ));
    assert!(!safe_in_a_family(
        Field::ParamType(0),
        param_as("Parent"),
        param_as("Child"),
        family
    ));
    assert!(param_type_is_safe(typed("int"), typed("Any")));
    assert!(!param_type_is_safe(typed("Any"), typed("int")));
}

#[test]
fn a_base_replaced_by_a_subclass_of_it_is_safe_and_by_its_ancestor_is_not() {
    let (old, new) = (
        extending("a", &["Exception"]),
        extending("a", &["ValueError"]),
    );
    assert!(safe_in_a_family(
        Field::SupertypeRemoved,
        old.clone(),
        new.clone(),
        vec![]
    ));
    assert!(!safe_in_a_family(Field::SupertypeRemoved, new, old, vec![]));
}

#[test]
fn an_annotation_that_appears_on_an_attribute_that_had_none_is_safe() {
    let attribute = |ty: Option<&str>| {
        let mut s = Symbol::new("pkg.a", Kind::Field, "a");
        s.visibility = Visibility::Public;
        s.ty = ty.map(TypeRef::text);
        s
    };
    let change = change(vec![attribute(None)], vec![attribute(Some("int"))]);
    let pair = SymbolPair {
        old: named(change.base().symbols()),
        new: named(change.head().symbols()),
    };
    let field = FieldChange::between(pair.old, pair.new)
        .into_iter()
        .find(|field| field.field() == &Field::Type)
        .expect("the annotation was added");
    assert!(Python::safe(&field, pair));
}

/// A public variable `pkg.a` holding `value`, and the field change of its value under Python's
/// complete comparison.
fn variable(path: &str, value: Option<&str>) -> Symbol {
    let name = path.rsplit('.').next().unwrap_or(path);
    let mut s = Symbol::new(path, Kind::Variable, name);
    s.visibility = Visibility::Public;
    s.parent = Some("pkg".into());
    s.value = value.map(String::from);
    s
}

/// The public package `pkg`, which holds the symbols of the test.
fn package() -> Symbol {
    let mut s = Symbol::new("pkg", Kind::Package, "pkg");
    s.visibility = Visibility::Public;
    s
}

/// Whether every field that differs for the symbol `path` is safe in the complete comparison.
fn changes_safe(old: Vec<Symbol>, new: Vec<Symbol>, path: &str) -> bool {
    let within = |symbols: Vec<Symbol>| std::iter::once(package()).chain(symbols).collect();
    let change = change(within(old), within(new));
    let pair = SymbolPair {
        old: change.base().get(path).unwrap(),
        new: change.head().get(path).unwrap(),
    };
    FieldChange::between(pair.old, pair.new)
        .iter()
        .all(|field| Python::safe_in(field, pair, &change))
}

fn bound_loosened(old: &str, new: &str) -> bool {
    let old = vec![variable("pkg.T", Some(old))];
    let new = vec![variable("pkg.T", Some(new))];
    changes_safe(old, new, "pkg.T")
}

#[test]
fn a_type_variable_bound_that_widens_is_safe_and_one_that_narrows_is_not() {
    assert!(bound_loosened(
        "TypeVar('T', bound=int)",
        "TypeVar('T', bound=float)"
    ));
    assert!(!bound_loosened(
        "TypeVar('T', bound=float)",
        "TypeVar('T', bound=int)"
    ));
}

#[test]
fn a_type_variable_that_drops_its_bound_is_safe_and_one_that_gains_a_bound_is_not() {
    assert!(bound_loosened("TypeVar('T', bound=int)", "TypeVar('T')"));
    assert!(!bound_loosened("TypeVar('T')", "TypeVar('T', bound=int)"));
}

#[test]
fn a_type_variable_that_changes_anything_besides_its_bound_is_not_safe() {
    assert!(!bound_loosened(
        "TypeVar('T', bound=int)",
        "TypeVar('T', bound=float, covariant=True)"
    ));
    assert!(!bound_loosened(
        "TypeVar('T', int, str)",
        "TypeVar('T', int, bytes)"
    ));
}

#[test]
fn a_constant_that_is_not_a_type_variable_and_changes_value_is_not_safe() {
    let changed = changes_safe(
        vec![variable("pkg.LIMIT", Some("1"))],
        vec![variable("pkg.LIMIT", Some("2"))],
        "pkg.LIMIT",
    );
    assert!(!changed);
}

/// A public function `pkg.<name>` with one required positional parameter `x` of the type `ty`.
fn callable(name: &str, ty: &str) -> Symbol {
    let mut s = typed(ty);
    s.id = format!("pkg.{name}");
    s.name = name.to_string();
    s.parent = Some("pkg".into());
    s
}

#[test]
fn a_function_kept_as_an_alias_of_the_function_that_replaced_it_is_safe() {
    let old = vec![callable("old_name", "int")];
    let new = vec![
        callable("new_name", "int"),
        variable("pkg.old_name", Some("new_name")),
    ];
    assert!(changes_safe(old, new, "pkg.old_name"));
}

#[test]
fn a_function_kept_as_an_alias_of_a_function_that_takes_other_calls_is_not_safe() {
    let old = vec![callable("old_name", "int")];
    let mut target = callable("new_name", "int");
    target.signature.as_mut().unwrap().params[0].name = "y".into();
    let new = vec![target, variable("pkg.old_name", Some("new_name"))];
    assert!(!changes_safe(old, new, "pkg.old_name"));
}

#[test]
fn a_function_that_becomes_an_attribute_that_names_nothing_is_not_safe() {
    let old = vec![callable("old_name", "int")];
    let new = vec![variable("pkg.old_name", Some("missing"))];
    assert!(!changes_safe(old.clone(), new, "pkg.old_name"));
    let plain = vec![variable("pkg.old_name", Some("5"))];
    assert!(!changes_safe(old, plain, "pkg.old_name"));
}

#[test]
fn a_parameter_annotated_through_an_alias_of_its_old_type_is_safe() {
    let old = vec![callable("a", "int")];
    let new = vec![
        callable("a", "IntAlias"),
        variable("pkg.IntAlias", Some("int")),
    ];
    assert!(changes_safe(old, new, "pkg.a"));
}

#[test]
fn a_parameter_annotated_through_an_alias_of_another_type_is_not_safe() {
    let old = vec![callable("a", "int")];
    let new = vec![
        callable("a", "IntAlias"),
        variable("pkg.IntAlias", Some("str")),
    ];
    assert!(!changes_safe(old, new, "pkg.a"));
}

#[test]
fn a_return_annotated_through_an_alias_of_its_old_type_is_safe() {
    let returning = |returns: &str| {
        let mut s = callable("a", "int");
        s.signature.as_mut().unwrap().returns = Some(TypeRef::text(returns));
        s
    };
    let old = vec![returning("int")];
    let new = vec![returning("IntAlias"), variable("pkg.IntAlias", Some("int"))];
    assert!(changes_safe(old, new, "pkg.a"));
}
