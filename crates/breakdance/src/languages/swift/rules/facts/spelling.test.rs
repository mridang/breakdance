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
