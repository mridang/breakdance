use super::*;

#[test]
fn an_entry_is_named_as_given() {
    let e = Kind::Method.entry("Foo.bar");
    assert_eq!(
        (Kind::Method.name(), e.name.as_str()),
        ("method", "Foo.bar")
    );
}

#[test]
fn declaration_words_name_declaration_kinds() {
    assert_eq!(
        Kind::declaration("extension-type"),
        Some(Kind::ExtensionType)
    );
    assert_eq!(Kind::declaration("method"), None);
}

#[test]
fn parameter_kinds_have_their_names() {
    assert_eq!(ParamKind::RequiredNamed.name(), "requiredNamed");
    assert_eq!(ParamKind::OptionalPositional.name(), "optionalPositional");
}
