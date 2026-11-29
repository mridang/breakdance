//! Checks the deprecation and internal marks a JSON dump gives through annotations and doc tags.

use crate::common::*;
use super_ast::java::parser::adapt;

const DEPRECATED: &str = r#"{"format":"java-api/1","types":[
  {"kind":"CLASS","qualifiedName":"p.Old","modifiers":["public"],
   "annotations":["@java.lang.Deprecated(since=\"2\", forRemoval=true)"],"doc":" x\n @deprecated use y\n"},
  {"kind":"CLASS","qualifiedName":"p.Hidden","modifiers":["public"],"annotations":["@com.x.Internal"]},
  {"kind":"CLASS","qualifiedName":"p.Plain","modifiers":["public"],"doc":"hi"}]}"#;

#[test]
fn the_deprecated_annotation_and_doc_tag_give_since_removal_and_message() {
    let s = adapt(DEPRECATED).unwrap();
    let dep = get(&s, "p.Old").deprecated.as_ref().unwrap();
    assert_eq!(dep.since.as_deref(), Some("2"));
    assert!(dep.for_removal);
    assert_eq!(dep.message.as_deref(), Some("use y"));
}

#[test]
fn an_internal_annotation_marks_the_type_internal() {
    let s = adapt(DEPRECATED).unwrap();
    assert!(get(&s, "p.Hidden").internal);
}

#[test]
fn a_plain_type_is_neither_deprecated_nor_internal() {
    let s = adapt(DEPRECATED).unwrap();
    let plain = get(&s, "p.Plain");
    assert!(plain.deprecated.is_none());
    assert!(!plain.internal);
}

#[test]
fn the_sample_has_no_deprecated_or_internal_symbols() {
    assert!(
        snap()
            .symbols
            .iter()
            .all(|s| s.deprecated.is_none() && !s.internal)
    );
}
