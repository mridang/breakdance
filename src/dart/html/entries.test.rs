use super::*;

#[test]
fn entry_is_named_as_given() {
    let e = entry("method", "Foo.bar");
    assert_eq!((e.kind, e.name.as_str()), ("method", "Foo.bar"));
}

#[test]
fn declaration_kinds_have_sections_and_members_do_not() {
    assert_eq!(section("extension-type"), Some("extensionTypes"));
    assert_eq!(section("method"), None);
}

#[test]
fn member_kinds_map_to_their_lists() {
    assert_eq!(list("function"), "functions");
    assert_eq!(list("field"), "fields");
    assert_eq!(list("variable"), "variables");
}
