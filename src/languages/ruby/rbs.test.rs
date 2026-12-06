//! Unit tests for `rbs`, kept beside the code they check.

use super::*;

/// A parenthesised list gives each parameter its name when it has one, and its type.
#[test]
fn a_list_gives_each_parameter_its_name_and_type() {
    let sig = RbsSignature::parse("(Integer a, ?Integer b, *untyped rest, key: Symbol) -> void")
        .expect("a signature");
    let named = |name: &str, ty: &str| RbsParam {
        name: Some(name.into()),
        ty: ty.into(),
    };
    assert_eq!(
        sig.params,
        vec![
            named("a", "Integer"),
            named("b", "Integer"),
            named("rest", "untyped"),
            named("key", "Symbol"),
        ]
    );
    assert_eq!(sig.returns.as_deref(), Some("void"));
}

/// An unnamed parameter keeps no name, and a type with spaces inside its brackets stays whole.
#[test]
fn an_unnamed_parameter_keeps_its_whole_type() {
    let sig = RbsSignature::parse("(Hash[Symbol, String], Integer) -> nil").expect("a signature");
    assert_eq!(sig.params[0].name, None);
    assert_eq!(sig.params[0].ty, "Hash[Symbol, String]");
    assert_eq!(sig.params[1].ty, "Integer");
}

/// A block between the list and the arrow is skipped, and the arrow may be the Unicode one.
#[test]
fn a_block_is_skipped_and_the_unicode_arrow_is_read() {
    let sig = RbsSignature::parse("(String) { () → void } → String").expect("a signature");
    assert_eq!(sig.params.len(), 1);
    assert_eq!(sig.returns.as_deref(), Some("String"));
}

/// Only the first overload is read.
#[test]
fn only_the_first_overload_is_read() {
    let sig = RbsSignature::parse("(Integer) -> void | (String) -> String").expect("a signature");
    assert_eq!(sig.params.len(), 1);
    assert_eq!(sig.returns.as_deref(), Some("void"));
}

/// A text with no parenthesised list is an attribute's bare type, which is its return type.
#[test]
fn a_bare_type_is_the_attribute_type() {
    let sig = RbsSignature::parse(" String ").expect("a type");
    assert!(sig.params.is_empty());
    assert_eq!(sig.returns.as_deref(), Some("String"));
}

/// An empty text gives no signature, and an unclosed list gives none.
#[test]
fn empty_or_unclosed_text_gives_none() {
    assert_eq!(RbsSignature::parse("  "), None);
    assert_eq!(RbsSignature::parse("(Integer a"), None);
}
