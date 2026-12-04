//! Unit tests for `types`, kept beside the private code they check.

use super::*;

#[test]
/// An optional type is nullable, and its element type is unwrapped from the collection form.
fn optional_and_collection_forms_are_read() {
    let optional = Types::new(&[]).parse("[Int]?");
    assert_eq!(optional.nullable, Some(true));
    assert_eq!(optional.origin, Origin::Builtin);
    assert_eq!(optional.args.len(), 1);
    assert_eq!(optional.args[0].text, "Int");
}

#[test]
/// A dictionary has its key and its value as arguments.
fn a_dictionary_has_its_key_and_value() {
    let t = Types::new(&[]).parse("[String : [Int]]");
    let args: Vec<&str> = t.args.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(args, ["String", "[Int]"]);
    assert_eq!(t.nullable, Some(false));
}

#[test]
/// A generic parameter in scope is a type parameter, not a named type.
fn a_generic_parameter_in_scope_is_a_type_parameter() {
    let t = Types::new(&["T"]).parse("T!");
    assert_eq!(t.origin, Origin::TypeParam);
    assert_eq!(t.target, None);
    assert_eq!(t.nullable, Some(true));
}

#[test]
/// `Optional<T>` is nullable, and a function type in its arguments stays whole.
fn optional_generic_keeps_function_arguments_whole() {
    let t = Types::new(&["T"]).parse("Optional<Result<(T) -> Void, Error>>");
    assert_eq!(t.nullable, Some(true));
    assert_eq!(t.args[0].args[0].text, "(T) -> Void");
    assert_eq!(t.args[0].args[1].text, "Error");
}

#[test]
/// `Any` and `AnyObject` are builtin; every other name, qualified or not, is unknown.
fn only_any_is_builtin() {
    let types = Types::new(&[]);
    assert_eq!(types.parse("AnyObject").origin, Origin::Builtin);
    assert_eq!(types.parse("Foundation.Data").origin, Origin::Unknown);
    assert_eq!(types.parse("Int").origin, Origin::Unknown);
}

#[test]
/// `any`, `some` and `inout` are dropped before a name is looked up.
fn existential_words_are_dropped_for_lookup() {
    let t = Types::new(&["T"]).parse("inout T");
    assert_eq!(t.origin, Origin::TypeParam);
    assert_eq!(t.text, "inout T");
}
