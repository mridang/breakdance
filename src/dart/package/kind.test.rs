use super::*;

#[test]
fn an_entry_is_named_as_given() {
    let e = Kind::Method.entry("Foo.bar");
    assert_eq!((e.kind, e.name.as_str()), ("method", "Foo.bar"));
}

#[test]
fn declaration_words_name_declaration_kinds() {
    assert_eq!(
        Kind::declaration("extension-type"),
        Some(Kind::ExtensionType)
    );
    assert_eq!(Kind::declaration("method"), None);
}
