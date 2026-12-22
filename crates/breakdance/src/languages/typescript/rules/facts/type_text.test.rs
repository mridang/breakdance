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

#[test]
fn an_array_widens_to_a_readonly_array_and_never_the_other_way() {
    let none = Declared(vec![]);
    assert!(fits_with("string[]", "readonly string[]", &none));
    assert!(fits_with("readonly string[]", "readonly string[]", &none));
    assert!(fits_with("Array<string>", "ReadonlyArray<string>", &none));
    assert!(fits_with(
        "string[] | undefined",
        "readonly string[] | undefined",
        &none
    ));
    assert!(!fits_with("readonly string[]", "string[]", &none));
    assert!(!fits_with("ReadonlyArray<string>", "Array<string>", &none));
    assert!(!fits_with("string[]", "readonly number[]", &none));
}

#[test]
fn a_function_type_gains_only_optional_or_rest_parameters() {
    let gains =
        |old: &str, new: &str| TypeText::new(old).gains_optional_params(&TypeText::new(new));
    assert!(gains(
        "(a: string) => void",
        "(a: string, b?: number) => void"
    ));
    assert!(gains(
        "(a: string) => void",
        "(a: string, ...rest: number[]) => void"
    ));
    assert!(gains("() => void", "(b?: number) => void"));
    assert!(!gains(
        "(a: string) => void",
        "(a: string, b: number) => void"
    ));
    assert!(!gains(
        "(a: string) => void",
        "(a: number, b?: number) => void"
    ));
    assert!(!gains(
        "(a: string) => void",
        "(a: string, b?: number) => string"
    ));
    assert!(!gains("(a: string) => void", "(a: string) => void"));
    assert!(!gains(
        "(a: string, b?: number) => void",
        "(a: string) => void"
    ));
    assert!(!gains("string", "(a?: string) => void"));
}

#[test]
fn substitute_replaces_whole_words_at_once_and_skips_string_literals() {
    let map = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let swap = map(&[("A", "B"), ("B", "A")]);
    assert_eq!(TypeText::substitute("Map<A, B>", &swap), "Map<B, A>");
    assert_eq!(TypeText::substitute("AB | \"A\"", &swap), "AB | \"A\"");
    assert_eq!(
        TypeText::substitute("T[]", &map(&[("T", "Item")])),
        "Item[]"
    );
}

#[test]
fn a_tuple_fits_a_tuple_whose_trailing_element_is_optional_but_not_the_reverse() {
    let none = Declared(vec![]);
    assert!(fits_with("[string, number]", "[string, number?]", &none));
    assert!(fits_with("[string]", "[string, number?]", &none));
    assert!(!fits_with("[string, number?]", "[string, number]", &none));
    assert!(!fits_with(
        "[string, number, boolean]",
        "[string, number?]",
        &none
    ));
    assert!(!fits_with("[string, string]", "[string, number?]", &none));
    assert!(fits_with(
        "[a: string, b: number]",
        "[a: string, b?: number]",
        &none
    ));
}

#[test]
fn an_object_literal_that_gains_only_optional_members_is_compatible() {
    let gains =
        |old: &str, new: &str| TypeText::new(old).gains_optional_members(&TypeText::new(new));
    assert!(gains("{ x: number }", "{ x: number; y?: number }"));
    assert!(!gains("{ x: number }", "{ x: number; y: number }"));
    assert!(!gains("{ x: number; y?: number }", "{ x: number }"));
    assert!(!gains("{ x: number }", "{ x: string; y?: number }"));
    assert!(!gains("{ x: number }", "{ x?: number; y?: number }"));
    assert!(!gains("{ x: number }", "{ x: number }"));
    assert!(!gains("number", "{ x: number }"));
}

#[test]
fn a_type_predicate_fits_boolean_and_boolean_never_fits_a_type_predicate() {
    let none = Declared(vec![]);
    assert!(fits_with("x is string", "boolean", &none));
    assert!(fits_with("this is Node", "boolean", &none));
    assert!(!fits_with("boolean", "x is string", &none));
    assert!(!fits_with("x is string", "string", &none));
    assert!(!fits_with("x is string", "x is number", &none));
    assert!(!fits_with("asserts x is string", "boolean", &none));
}

#[test]
fn a_record_and_the_index_signature_it_is_defined_as_fit_each_other() {
    let none = Declared(vec![]);
    let (record, index) = ("Record<string, number>", "{ [key: string]: number }");
    assert!(fits_with(record, index, &none));
    assert!(fits_with(index, record, &none));
    assert!(fits_with(record, "{ [name: string]: number; }", &none));
    assert!(fits_with(
        "Record<number, string>",
        "{ [i: number]: string }",
        &none
    ));
}

#[test]
fn a_record_and_an_index_signature_with_another_value_or_key_type_do_not_fit() {
    let none = Declared(vec![]);
    assert!(!fits_with(
        "Record<string, number>",
        "{ [key: string]: string }",
        &none
    ));
    assert!(!fits_with(
        "{ [key: string]: number }",
        "Record<string, string>",
        &none
    ));
    assert!(!fits_with(
        "Record<number, number>",
        "{ [key: string]: number }",
        &none
    ));
    assert!(!fits_with(
        "Record<string, number>",
        "{ readonly [key: string]: string }",
        &none
    ));
}

#[test]
fn a_record_whose_value_widens_still_fits_its_index_signature_spelling() {
    let none = Declared(vec![]);
    assert!(fits_with(
        "Record<string, number>",
        "{ [key: string]: number | string }",
        &none
    ));
    assert!(!fits_with(
        "Record<string, number | string>",
        "{ [key: string]: number }",
        &none
    ));
}
