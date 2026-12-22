//! Unit tests for `spelling`, kept beside the code they check.

use super::*;

fn aliases(pairs: &[(&str, &str)]) -> Aliases {
    pairs
        .iter()
        .map(|(a, t)| (a.to_string(), t.to_string()))
        .collect()
}

#[test]
fn a_dictionary_is_one_type_in_either_spelling() {
    let none = Aliases::new();
    assert_eq!(
        canonical("Dictionary<String, Int>", &none),
        canonical("[String: Int]", &none)
    );
    assert_ne!(
        canonical("Dictionary<String, Int>", &none),
        canonical("[String: Double]", &none)
    );
}

#[test]
fn an_optional_is_one_type_in_either_spelling() {
    let none = Aliases::new();
    assert_eq!(canonical("Optional<Int>", &none), canonical("Int?", &none));
    assert_eq!(
        canonical("Optional<[Int]>", &none),
        canonical("[Int]?", &none)
    );
    assert_ne!(canonical("Optional<Int>", &none), canonical("Int", &none));
    assert_eq!(canonical("Array<Int>", &none), canonical("[Int]", &none));
}

#[test]
fn an_alias_is_the_type_it_names() {
    let known = aliases(&[("Count", "Int")]);
    assert_eq!(canonical("Count", &known), canonical("Int", &known));
    assert_eq!(canonical("[Count]", &known), canonical("[Int]", &known));
    assert_ne!(canonical("Count", &known), canonical("String", &known));
    assert_ne!(canonical("Other.Count", &known), canonical("Int", &known));
}

#[test]
fn a_label_inside_a_function_type_is_not_part_of_the_type() {
    let none = Aliases::new();
    assert_eq!(
        canonical("(_ x: Int) -> Void", &none),
        canonical("(Int) -> Void", &none)
    );
    assert_eq!(
        canonical("(_ a: Int, _ b: String) -> Bool", &none),
        canonical("(Int, String) -> Bool", &none)
    );
}

#[test]
fn a_label_of_a_tuple_is_part_of_the_type() {
    let none = Aliases::new();
    assert_ne!(
        canonical("(x: Int, y: Int)", &none),
        canonical("(Int, Int)", &none)
    );
    assert_ne!(
        canonical("(x: Int, y: Int)", &none),
        canonical("(a: Int, b: Int)", &none)
    );
}

#[test]
fn an_empty_tuple_result_is_void() {
    let none = Aliases::new();
    assert_eq!(canonical("() -> ()", &none), canonical("() -> Void", &none));
    assert_eq!(
        canonical("(Int) -> Swift.Void", &none),
        canonical("(Int) -> ()", &none)
    );
    assert_ne!(canonical("() -> ()", &none), canonical("() -> Int", &none));
    assert_ne!(
        canonical("() -> () -> Int", &none),
        canonical("() -> Void -> Int", &none)
    );
}

#[test]
fn the_order_of_a_protocol_composition_has_no_meaning() {
    let none = Aliases::new();
    assert_eq!(
        canonical("CustomStringConvertible & Sendable", &none),
        canonical("Sendable & CustomStringConvertible", &none)
    );
    assert_eq!(canonical("any A & B", &none), canonical("any B & A", &none));
    assert_ne!(canonical("A & B", &none), canonical("A & C", &none));
    assert_ne!(canonical("some A & B", &none), canonical("A & B", &none));
}

#[test]
fn an_existential_marked_with_any_is_the_bare_protocol() {
    let none = Aliases::new();
    assert_eq!(canonical("any Error", &none), canonical("Error", &none));
    assert_eq!(canonical("[any Error]", &none), canonical("[Error]", &none));
    assert_eq!(
        canonical("(any A & B)?", &none),
        canonical("(A & B)?", &none)
    );
    assert_ne!(canonical("some Error", &none), canonical("Error", &none));
    assert_ne!(canonical("many Error", &none), canonical("Error", &none));
}
