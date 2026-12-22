//! Unit tests for `object`, kept beside the code they check.

use super::*;

fn names(literal: &ObjectLiteral) -> Vec<&str> {
    literal.members().iter().map(|m| m.name.as_str()).collect()
}

#[test]
fn a_function_typed_member_is_a_method_with_its_parameters_and_return_type() {
    let literal = ObjectLiteral::parse(
        "{ publish: (config: Config, context: Context, runner?: Runner) => Promise<void>; }",
    )
    .unwrap();
    let member = &literal.members()[0];
    assert_eq!((member.name.as_str(), member.optional), ("publish", false));
    let MemberType::Method(sig) = &member.member else {
        panic!("expected a method");
    };
    let params: Vec<(&str, bool)> = sig
        .params
        .as_ref()
        .unwrap()
        .iter()
        .map(|p| (p.name.as_str(), p.optional))
        .collect();
    assert_eq!(
        params,
        vec![("config", false), ("context", false), ("runner", true)]
    );
    assert_eq!(sig.ty.as_deref(), Some("Promise<void>"));
}

#[test]
fn a_property_keeps_its_type_text_and_optional_and_readonly_marks() {
    let literal = ObjectLiteral::parse("{ readonly retries?: number; name: string }").unwrap();
    let [retries, name] = literal.members() else {
        panic!("expected two members");
    };
    assert!(retries.readonly && retries.optional);
    assert!(matches!(&retries.member, MemberType::Property(Some(t)) if t == "number"));
    assert!(!name.readonly && !name.optional);
    assert!(matches!(&name.member, MemberType::Property(Some(t)) if t == "string"));
}

#[test]
fn a_method_written_with_parentheses_is_a_method() {
    let literal = ObjectLiteral::parse("{ get(key: string): string | undefined }").unwrap();
    let MemberType::Method(sig) = &literal.members()[0].member else {
        panic!("expected a method");
    };
    assert_eq!(sig.ty.as_deref(), Some("string | undefined"));
    assert_eq!(sig.key(), "string");
}

#[test]
fn members_may_be_separated_by_commas_and_commas_inside_a_parameter_list_are_not_separators() {
    let literal = ObjectLiteral::parse("{ a: (x: A, y: B) => C, b: D }").unwrap();
    assert_eq!(names(&literal), vec!["a", "b"]);
}

#[test]
fn a_text_that_is_not_an_object_literal_is_not_read() {
    assert!(ObjectLiteral::parse("string").is_none());
    assert!(ObjectLiteral::parse("{ a: string } | null").is_none());
    assert!(ObjectLiteral::parse("Promise<{ a: string }>").is_none());
}

#[test]
fn an_index_signature_is_not_a_named_member() {
    assert!(ObjectLiteral::parse("{ [key: string]: number }").is_none());
}

#[test]
fn an_empty_object_literal_has_no_members() {
    assert!(ObjectLiteral::parse("{}").unwrap().members().is_empty());
}

#[test]
fn an_index_signature_reads_as_its_key_and_value_types() {
    assert_eq!(
        ObjectLiteral::index_signature("{ [key: string]: number }"),
        Some(("string".to_string(), "number".to_string()))
    );
    assert_eq!(
        ObjectLiteral::index_signature("{ [i: number]: Array<string>; }"),
        Some(("number".to_string(), "Array<string>".to_string()))
    );
}

#[test]
fn a_text_that_is_more_than_one_index_signature_is_not_read() {
    assert!(ObjectLiteral::index_signature("{ readonly [key: string]: number }").is_none());
    assert!(ObjectLiteral::index_signature("{ [key: string]: number; a: string }").is_none());
    assert!(ObjectLiteral::index_signature("{ a: string }").is_none());
    assert!(ObjectLiteral::index_signature("Record<string, number>").is_none());
}
