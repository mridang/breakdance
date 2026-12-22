//! Unit tests for `type_var`, kept beside the code they check.

use super::*;

#[test]
fn a_declaration_is_read_into_its_bound_and_its_other_arguments() {
    let parsed = TypeVarText::parse("TypeVar('T', bound=int)").unwrap();
    assert_eq!(parsed.bound, Some("int"));
    assert_eq!(parsed.rest, vec!["'T'"]);
}

#[test]
fn a_bound_with_brackets_and_commas_stays_whole() {
    let parsed = TypeVarText::parse("typing.TypeVar('T', bound=dict[str, int], covariant=True)");
    let parsed = parsed.unwrap();
    assert_eq!(parsed.bound, Some("dict[str, int]"));
    assert_eq!(parsed.rest, vec!["'T'", "covariant=True"]);
}

#[test]
fn a_declaration_without_a_bound_has_none() {
    let parsed = TypeVarText::parse("TypeVar('T', int, str)").unwrap();
    assert_eq!(parsed.bound, None);
    assert_eq!(parsed.rest, vec!["'T'", "int", "str"]);
}

#[test]
fn text_that_is_not_a_type_variable_is_not_read() {
    assert!(TypeVarText::parse("dict(a=1)").is_none());
    assert!(TypeVarText::parse("5").is_none());
    assert!(TypeVarText::parse("TypeVar('T'").is_none());
}
