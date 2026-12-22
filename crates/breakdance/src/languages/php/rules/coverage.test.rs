//! Unit tests for the PHP coverage, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::SymbolKind;

/// A public symbol of the kind with optional parameters.
fn symbol(qualified: &str, kind: SymbolKind, value: Option<&str>, params: Vec<Param>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified.into(),
        kind: Some(kind.as_str().into()),
        source_kind: kind.as_str().to_ascii_lowercase(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: value.map(String::from),
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, Some(None), false, params).with_shape(Shape::default())
}

/// A parameter at the position, with its name and written type.
fn param(at: i64, name: &str, type_text: &str) -> Param {
    Param::new(at, name.into(), Some(type_text.into()))
}

/// Whether the coverage calls the change safe, for the pair of symbols.
fn safe(field: Field, before: &str, after: &str, old: &Symbol, new: &Symbol) -> bool {
    Php::safe(
        &FieldChange::new(field, before, after),
        SymbolPair { old, new },
    )
}

#[test]
fn a_removed_trailing_optional_parameter_is_safe() {
    let optional = param(1, "options", "array").with_passing(true, "positional".into(), None);
    let old = symbol(
        "C::run()",
        SymbolKind::Method,
        None,
        vec![param(0, "one", "int"), optional],
    );
    let new = symbol(
        "C::run()",
        SymbolKind::Method,
        None,
        vec![param(0, "one", "int")],
    );
    assert!(safe(Field::ParamRemoved(1), "options", "", &old, &new));
}

#[test]
fn a_removed_trailing_required_parameter_is_not_safe() {
    let old = symbol(
        "C::run()",
        SymbolKind::Method,
        None,
        vec![param(0, "one", "int"), param(1, "two", "int")],
    );
    let new = symbol(
        "C::run()",
        SymbolKind::Method,
        None,
        vec![param(0, "one", "int")],
    );
    assert!(!safe(Field::ParamRemoved(1), "two", "", &old, &new));
}

#[test]
fn a_removed_parameter_that_shifts_the_ones_after_it_is_breaking() {
    let old = symbol(
        "run()",
        SymbolKind::Function,
        None,
        vec![
            param(0, "a", "int"),
            param(1, "b", "int"),
            param(2, "c", "int"),
        ],
    );
    let new = symbol(
        "run()",
        SymbolKind::Function,
        None,
        vec![param(0, "a", "int"), param(1, "c", "int")],
    );
    assert!(!safe(Field::ParamRemoved(1), "b", "", &old, &new));
}

#[test]
fn a_wider_type_on_a_constructor_is_safe() {
    let old = symbol(
        "C::__construct()",
        SymbolKind::Constructor,
        None,
        vec![param(0, "a", "int")],
    );
    let new = symbol(
        "C::__construct()",
        SymbolKind::Constructor,
        None,
        vec![param(0, "a", "int|string")],
    );
    assert!(safe(Field::ParamType(0), "int", "int|string", &old, &new));
}

#[test]
fn a_wider_type_on_a_function_is_safe() {
    let old = symbol(
        "changed()",
        SymbolKind::Function,
        None,
        vec![param(0, "a", "int")],
    );
    let new = symbol(
        "changed()",
        SymbolKind::Function,
        None,
        vec![param(0, "a", "?int")],
    );
    assert!(safe(Field::ParamType(0), "int", "?int", &old, &new));
}

#[test]
fn a_wider_type_on_a_concrete_method_is_safe() {
    let old = symbol(
        "C::m()",
        SymbolKind::Method,
        None,
        vec![param(0, "a", "int")],
    );
    let new = symbol(
        "C::m()",
        SymbolKind::Method,
        None,
        vec![param(0, "a", "int|string")],
    );
    assert!(safe(Field::ParamType(0), "int", "int|string", &old, &new));
}

#[test]
fn a_wider_type_on_an_abstract_method_is_breaking() {
    let old = Symbol::new(
        SymbolRow {
            id: 1,
            qualified: "C::m()".into(),
            name: "C::m()".into(),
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
        },
        Some(None),
        false,
        vec![param(0, "a", "int")],
    )
    .with_shape(Shape::new(
        std::collections::BTreeSet::from(["abstract".to_string()]),
        Vec::new(),
        Vec::new(),
        std::collections::BTreeMap::new(),
    ));
    let new = symbol(
        "C::m()",
        SymbolKind::Method,
        None,
        vec![param(0, "a", "int|string")],
    );
    assert!(!safe(Field::ParamType(0), "int", "int|string", &old, &new));
}

#[test]
fn a_narrower_type_on_a_constructor_is_breaking() {
    let old = symbol(
        "C::__construct()",
        SymbolKind::Constructor,
        None,
        vec![param(0, "a", "int|string")],
    );
    let new = symbol(
        "C::__construct()",
        SymbolKind::Constructor,
        None,
        vec![param(0, "a", "int")],
    );
    assert!(!safe(Field::ParamType(0), "int|string", "int", &old, &new));
}

#[test]
fn a_property_gaining_an_explicit_null_default_is_safe() {
    let old = symbol("C::$p", SymbolKind::Property, None, Vec::new());
    let new = symbol("C::$p", SymbolKind::Property, Some("null"), Vec::new());
    assert!(safe(Field::Value, "", "null", &old, &new));
}

#[test]
fn a_property_default_that_changes_is_breaking() {
    let old = symbol("C::$p", SymbolKind::Property, Some("1"), Vec::new());
    let new = symbol("C::$p", SymbolKind::Property, Some("2"), Vec::new());
    assert!(!safe(Field::Value, "1", "2", &old, &new));
}

#[test]
fn a_constant_gaining_a_null_value_is_breaking() {
    let old = symbol("C::A", SymbolKind::Constant, None, Vec::new());
    let new = symbol("C::A", SymbolKind::Constant, Some("null"), Vec::new());
    assert!(!safe(Field::Value, "", "null", &old, &new));
}

#[test]
fn a_generic_safe_change_stays_safe() {
    let old = symbol("f", SymbolKind::Function, None, Vec::new());
    let new = symbol("f", SymbolKind::Function, None, Vec::new());
    assert!(safe(Field::SupertypeAdded, "", "extends Base", &old, &new));
}
