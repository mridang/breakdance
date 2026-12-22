//! Unit tests for `jdk`, kept beside the code they check.

use super::*;

#[test]
fn a_boxed_number_has_number_as_a_supertype() {
    assert!(supertypes("java.lang.Integer").contains("java.lang.Number"));
}

#[test]
fn a_collection_class_reaches_every_interface_above_it() {
    let up = supertypes("java.util.ArrayList");
    for name in [
        "java.util.List",
        "java.util.Collection",
        "java.lang.Iterable",
    ] {
        assert!(up.contains(name), "{name}");
    }
}

#[test]
fn a_string_is_not_a_number() {
    assert!(!supertypes("java.lang.String").contains("java.lang.Number"));
}

#[test]
fn only_listed_types_are_known() {
    assert!(knows("java.lang.Integer"));
    assert!(!knows("p.Custom"));
}
