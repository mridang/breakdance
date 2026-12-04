//! Unit tests for `types`, kept beside the code they check.

use super::*;
use crate::model::Origin;

/// A list splits outside brackets and string literals, and drops its empty parts.
#[test]
fn a_list_ignores_separators_in_brackets_and_strings() {
    assert_eq!(
        Types::list("Map<K, V>, @A(\"x, y\") int, , T"),
        vec!["Map<K,V>", "@A(\"x,y\") int", "T"]
    );
    assert!(Types::list("").is_empty());
}

/// An annotation ends at its closing parenthesis, even with one quoted inside.
#[test]
fn annotations_end_at_their_closing_parenthesis_even_with_one_quoted() {
    assert_eq!(
        Types::annotations("@A @B(v = \"a ) b\") @C.D(1) int x"),
        vec!["@A", "@B(v = \"a ) b\")", "@C.D(1)"]
    );
}

/// A variadic parameter reads as an array, and keeps its annotations.
#[test]
fn varargs_read_as_arrays_and_mark_the_parameter_variadic() {
    let params = Types::parameters("final java.lang.String a, @N int... rest");
    assert!(!params[0].variadic);
    assert_eq!(params[0].ty, "java.lang.String");
    assert!(params[1].variadic);
    assert_eq!(params[1].ty, "int[]");
    assert_eq!(params[1].annotations, vec!["@N"]);
}

/// The text inside a leading parenthesis ends at the one that closes it.
#[test]
fn the_text_inside_parentheses_ends_at_the_closing_one() {
    assert_eq!(
        Types::inside("(int a, Map<K,V> m) throws X"),
        "int a, Map<K,V> m"
    );
    assert_eq!(Types::inside("int a"), "");
}

/// Type parameters keep their bounds, normalized.
#[test]
fn type_parameters_keep_their_bounds() {
    let params = Types::type_params("Box<T extends Comparable<T> & java.io.Serializable, U>");
    assert_eq!(params[0].0, "T");
    assert_eq!(params[0].1, vec!["Comparable<T>", "java.io.Serializable"]);
    assert!(params[1].1.is_empty());
}

/// Implied modifiers whose condition holds join the printed ones in javadoc's order, once each,
/// and the keyword that names a type's kind is dropped.
#[test]
fn implied_modifiers_are_added_in_printed_order() {
    let implied = [("public", true), ("abstract", true), ("final", false)];
    assert_eq!(
        Types::modifiers("default", &implied),
        vec!["public", "abstract", "default"]
    );
    let implied = [("static", true), ("public", true)];
    assert_eq!(
        Types::modifiers("public odd interface odd", &implied),
        vec!["public", "static", "odd"]
    );
}

/// Erasure drops type arguments and whitespace.
#[test]
fn erasure_drops_type_arguments_and_whitespace() {
    assert_eq!(Types::erase("Map<K, V>[]"), "Map[]");
    assert_eq!(Types::erase("int"), "int");
}

/// A type variable in scope is a type parameter, and a bare unknown name stays unknown.
#[test]
fn a_type_variable_in_scope_is_its_own_origin() {
    let types = Types::new("", []);
    let scope = Scope::of_names(&["T"]);
    assert_eq!(types.parse("T", &scope, false).origin, Origin::TypeParam);
    let list = types.parse("List<T>", &scope, false);
    assert_eq!(list.args[0].origin, Origin::TypeParam);
    assert_eq!(types.parse("Widget", &scope, false).origin, Origin::Unknown);
}

/// An array takes the origin of its element, and only a bare primitive is not nullable.
#[test]
fn an_array_takes_the_origin_of_its_element() {
    let types = Types::new("", []);
    let scope = Scope::default();
    let strings = types.parse("java.lang.String[]", &scope, false);
    assert_eq!(strings.origin, Origin::Builtin);
    assert_eq!(types.parse("int[]", &scope, false).nullable, None);
    assert_eq!(types.parse("int", &scope, false).nullable, Some(false));
    assert_eq!(types.parse("void", &scope, false).nullable, None);
    assert_eq!(types.parse("int", &scope, true).nullable, Some(true));
}

/// A declared id resolves to itself.
#[test]
fn a_declared_id_is_internal() {
    let types = Types::new("demo", ["demo.Box".to_string()]);
    let boxed = types.parse("demo.Box", &Scope::default(), false);
    assert_eq!(boxed.origin, Origin::Internal);
    assert_eq!(boxed.target.as_deref(), Some("demo.Box"));
}
