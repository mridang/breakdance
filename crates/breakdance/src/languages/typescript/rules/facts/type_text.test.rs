//! Unit tests for `type_text`, kept beside the private code they check.

use super::*;

#[test]
fn assignable_accepts_literal_unions_and_rejects_unrelated_types() {
    let none = Declared(vec![]);
    let fits = |src: &str, dst: &str| fits_with(src, dst, &none);
    assert!(fits("\"a\" | \"b\"", "string"));
    assert!(fits("string", "string | number"));
    assert!(fits("1", "number"));
    assert!(!fits("string", "number"));
    assert!(!fits("string | number", "string"));
    assert!(!fits("Map<string, number>", "Map<string, string>"));
}

/// Aliases from a fixed list of `(name, definition)` pairs.
struct Declared(Vec<(&'static str, &'static str)>);

impl Aliases for Declared {
    fn definition(&self, name: &str) -> Option<String> {
        let found = self.0.iter().find(|(alias, _)| *alias == name);
        found.map(|(_, def)| def.to_string())
    }
}

fn fits_with(src: &str, dst: &str, aliases: &dyn Aliases) -> bool {
    TypeText::new(src).assignable_with(&TypeText::new(dst), aliases)
}

#[test]
fn a_generic_fits_when_each_argument_fits() {
    let none = Declared(vec![]);
    assert!(fits_with(
        "Promise<string>",
        "Promise<string | number>",
        &none
    ));
    assert!(!fits_with("Promise<boolean>", "Promise<void>", &none));
    assert!(!fits_with("Promise<void>", "Promise<boolean>", &none));
    assert!(!fits_with("Promise<string>", "Array<string>", &none));
}

#[test]
fn a_boolean_does_not_fit_the_literal_true_but_true_fits_boolean() {
    let none = Declared(vec![]);
    assert!(!fits_with("boolean", "true", &none));
    assert!(fits_with("true", "boolean", &none));
}

#[test]
fn a_named_alias_is_expanded_to_its_definition_on_either_side() {
    let release = Declared(vec![("ReleaseType", "\"major\" | \"minor\" | \"patch\"")]);
    assert!(fits_with("ReleaseType | null", "string | null", &release));
    assert!(fits_with(
        "Promise<ReleaseType | null>",
        "Promise<string | null>",
        &release
    ));
    assert!(!fits_with("string | null", "ReleaseType | null", &release));
    assert!(fits_with("\"minor\"", "ReleaseType", &release));
    assert!(!fits_with("\"beta\"", "ReleaseType", &release));
}

#[test]
fn a_name_without_a_definition_is_compared_as_written() {
    let none = Declared(vec![]);
    assert!(!fits_with("ReleaseType", "string", &none));
}

#[test]
fn an_alias_that_refers_to_itself_gives_up_instead_of_looping() {
    let cycle = Declared(vec![("A", "A")]);
    assert!(!fits_with("A", "string", &cycle));
}

/// Aliases that declare only generic defaults, from a list of `(name, defaults)` pairs.
struct Defaults(Vec<(&'static str, Vec<Option<&'static str>>)>);

impl Aliases for Defaults {
    fn definition(&self, _name: &str) -> Option<String> {
        None
    }

    fn defaults(&self, name: &str) -> Option<Vec<Option<String>>> {
        let found = self.0.iter().find(|(alias, _)| *alias == name);
        found.map(|(_, defaults)| defaults.iter().map(|d| d.map(String::from)).collect())
    }
}

/// Whether each text fits the other, so the two name the same type.
fn same_type(a: &str, b: &str, aliases: &dyn Aliases) -> bool {
    fits_with(a, b, aliases) && fits_with(b, a, aliases)
}

#[test]
fn a_reference_with_its_declared_default_argument_is_the_bare_name() {
    let matcher = Defaults(vec![("Matcher", vec![Some("string")])]);
    assert!(same_type("Matcher<string>", "Matcher", &matcher));
    assert!(same_type(
        "readonly Matcher<string>[]",
        "readonly Matcher[]",
        &matcher
    ));
}

#[test]
fn a_default_argument_is_dropped_only_from_the_end_of_the_list() {
    let pair = Defaults(vec![("Pair", vec![Some("string"), Some("number")])]);
    assert!(same_type("Pair<string, number>", "Pair<string>", &pair));
    assert!(!same_type("Pair<number, string>", "Pair<number>", &pair));
}

#[test]
fn an_argument_that_differs_from_its_default_is_kept() {
    let matcher = Defaults(vec![("Matcher", vec![Some("string")])]);
    assert!(!same_type("Matcher<number>", "Matcher", &matcher));
}

#[test]
fn a_type_parameter_named_in_place_of_the_default_is_kept() {
    let matcher = Defaults(vec![("Matcher", vec![Some("string")])]);
    assert!(!same_type(
        "readonly Matcher<T>[]",
        "readonly Matcher[]",
        &matcher
    ));
}

#[test]
fn a_parameter_without_a_default_keeps_its_argument() {
    let matcher = Defaults(vec![("Matcher", vec![None])]);
    assert!(!same_type("Matcher<string>", "Matcher", &matcher));
}
