//! Unit tests for `field`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::type_param::TypeParam;

/// A symbol for the tests: its kind, visibility, type, return type, value and parameters.
struct Spec<'a> {
    kind: &'a str,
    visibility: &'a str,
    type_text: Option<&'a str>,
    returns: Option<&'a str>,
    value: Option<&'a str>,
    params: Vec<Param>,
    modifiers: &'a [&'a str],
    supertypes: &'a [&'a str],
    generics: &'a [(&'a str, &'a [&'a str])],
}

impl Default for Spec<'_> {
    fn default() -> Self {
        Spec {
            kind: "function",
            visibility: "public",
            type_text: None,
            returns: None,
            value: None,
            params: Vec::new(),
            modifiers: &[],
            supertypes: &[],
            generics: &[],
        }
    }
}

impl Spec<'_> {
    /// The symbol the spec describes.
    fn build(self) -> Symbol {
        let row = SymbolRow {
            id: 1,
            qualified: "pkg.f".into(),
            name: "f".into(),
            kind: None,
            source_kind: self.kind.into(),
            visibility: Some(self.visibility.into()),
            internal: false,
            deprecated: false,
            parent_id: None,
            parent_name: None,
            value: self.value.map(String::from),
            type_text: self.type_text.map(String::from),
            file: None,
            line: None,
        };
        let shape = Shape::new(
            self.modifiers.iter().map(|m| m.to_string()).collect(),
            self.supertypes
                .iter()
                .map(|s| ("extends".to_string(), s.to_string()))
                .collect(),
            self.generics
                .iter()
                .map(|(name, bounds)| {
                    TypeParam::new(
                        name.to_string(),
                        bounds.iter().map(|b| b.to_string()).collect(),
                    )
                })
                .collect(),
            Default::default(),
        );
        let signature = Some(self.returns.map(String::from));
        Symbol::new(row, signature, false, self.params).with_shape(shape)
    }
}

/// A parameter at `at` with a name and a type.
fn param(at: i64, name: &str, ty: &str) -> Param {
    Param::new(at, name.into(), Some(ty.into()))
}

/// The fields that differ between two specs.
fn fields(old: Spec<'_>, new: Spec<'_>) -> Vec<Field> {
    FieldChange::between(&old.build(), &new.build())
        .into_iter()
        .map(|change| change.field().clone())
        .collect()
}

#[test]
fn identical_symbols_have_no_changes() {
    assert!(fields(Spec::default(), Spec::default()).is_empty());
}

#[test]
fn a_changed_declared_type_is_a_type_change() {
    let old = Spec {
        kind: "variable",
        type_text: Some("{ a: number; b: string }"),
        ..Spec::default()
    };
    let new = Spec {
        kind: "variable",
        type_text: Some("{ a: number }"),
        ..Spec::default()
    };
    assert_eq!(fields(old, new), vec![Field::Type]);
}

#[test]
fn a_changed_kind_visibility_return_and_value_are_each_reported() {
    let old = Spec {
        returns: Some("number"),
        value: Some("1"),
        ..Spec::default()
    };
    let new = Spec {
        kind: "method",
        visibility: "protected",
        returns: Some("string"),
        value: Some("2"),
        ..Spec::default()
    };
    assert_eq!(
        fields(old, new),
        vec![Field::Kind, Field::Visibility, Field::Returns, Field::Value]
    );
}

#[test]
fn parameters_are_matched_by_position() {
    let old = Spec {
        params: vec![param(0, "a", "string"), param(1, "b", "number")],
        ..Spec::default()
    };
    let new = Spec {
        params: vec![param(0, "renamed", "string"), param(1, "b", "string")],
        ..Spec::default()
    };
    assert_eq!(fields(old, new), vec![Field::ParamType(1)]);
}

#[test]
fn a_parameter_only_one_side_has_is_added_or_removed() {
    let one = Spec {
        params: vec![param(0, "a", "string")],
        ..Spec::default()
    };
    let two = Spec {
        params: vec![param(0, "a", "string"), param(1, "b", "number")],
        ..Spec::default()
    };
    let three = Spec {
        params: vec![param(0, "a", "string"), param(1, "b", "number")],
        ..Spec::default()
    };
    let none = Spec::default();
    assert_eq!(fields(one, two), vec![Field::ParamAdded(1)]);
    assert_eq!(
        fields(three, none),
        vec![Field::ParamRemoved(0), Field::ParamRemoved(1)]
    );
}

#[test]
fn a_parameter_that_became_optional_changes_its_passing() {
    let required = Spec {
        params: vec![param(0, "a", "string")],
        ..Spec::default()
    };
    let optional = Spec {
        params: vec![param(0, "a", "string").with_passing(true, String::new(), None)],
        ..Spec::default()
    };
    let changes = FieldChange::between(&required.build(), &optional.build());
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].field(), &Field::ParamPassing(0));
    assert_eq!(changes[0].after(), "optional");
}

#[test]
fn modifiers_and_supertypes_are_compared_as_sets() {
    let old = Spec {
        modifiers: &["static", "final"],
        supertypes: &["Base"],
        ..Spec::default()
    };
    let new = Spec {
        modifiers: &["static", "abstract"],
        supertypes: &["Other"],
        ..Spec::default()
    };
    assert_eq!(
        fields(old, new),
        vec![
            Field::ModifierAdded,
            Field::ModifierRemoved,
            Field::SupertypeAdded,
            Field::SupertypeRemoved
        ]
    );
}

#[test]
fn type_parameters_compare_names_and_bounds() {
    let old = Spec {
        generics: &[("T", &[])],
        ..Spec::default()
    };
    let new = Spec {
        generics: &[("T", &["Comparable"])],
        ..Spec::default()
    };
    assert_eq!(fields(old, new), vec![Field::TypeParams]);
}

#[test]
fn describe_names_the_field_and_both_values() {
    let change = FieldChange::new(Field::Type, "\"a\" | \"b\"", "\"a\"");
    assert_eq!(change.describe(), "type changed: \"a\" | \"b\" -> \"a\"");
    let added = FieldChange::new(Field::ParamAdded(2), "", "retries: number");
    assert_eq!(added.describe(), "parameter retries: number was added");
    let gone = FieldChange::new(Field::Returns, "string", "");
    assert_eq!(gone.describe(), "return type changed: string -> none");
}
