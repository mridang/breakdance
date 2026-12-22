//! Unit tests for the type parameter names, kept beside the code they check.

use super::*;

/// The names of a scope.
fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn a_renamed_type_parameter_reads_the_same() {
    let old = canonical("func(T) U", &names(&["T", "U"]));
    let new = canonical("func(A) B", &names(&["A", "B"]));
    assert_eq!(old, new);
    assert_eq!(old, "func($0) $1");
}

#[test]
fn swapped_type_parameters_read_differently() {
    let old = canonical("func(T) U", &names(&["T", "U"]));
    let new = canonical("func(T) U", &names(&["U", "T"]));
    assert_ne!(old, new);
}

#[test]
fn a_qualified_name_is_not_a_type_parameter() {
    let text = "map[string]ex.com/m/p.T";
    assert_eq!(canonical(text, &names(&["T", "p", "m"])), text);
}

#[test]
fn a_type_parameter_inside_a_generic_argument_is_replaced() {
    let text = "ex.com/m/p.Ring[T]";
    assert_eq!(canonical(text, &names(&["T"])), "ex.com/m/p.Ring[$0]");
}

#[test]
fn a_longer_name_that_starts_like_a_type_parameter_stays() {
    assert_eq!(canonical("Time", &names(&["T"])), "Time");
}

#[test]
fn the_arguments_of_a_receiver_are_its_type_parameters() {
    assert_eq!(arguments("*ex.com/m/p.Ring[E]"), ["E"]);
    assert_eq!(arguments("ex.com/m/p.Pair[K, V]"), ["K", "V"]);
    assert!(arguments("ex.com/m/p.Plain").is_empty());
}
