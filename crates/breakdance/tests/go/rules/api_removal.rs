//! Removal rule: removing a public object is flagged, while methods of unexported types are not
//! API.

use super::*;

#[test]
fn removing_a_public_function_gives_one_object_declaration_removed_finding() {
    let old = make_snapshot(vec![make_function("example.com/lib.New", &[], None)]);
    let new = make_snapshot(vec![]);
    let findings = run("OBJECT_DECLARATION_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "example.com/lib.New");
    assert_eq!(
        findings[0].message,
        "The function New was removed. Code that uses it fails."
    );
    assert_eq!(findings[0].file.as_deref(), Some("lib.go"));
}

#[test]
fn a_method_of_an_unexported_type_is_not_api() {
    let hidden = |id: &str| {
        let mut s = make_symbol(id, Kind::Struct, Some("example.com/lib"));
        s.visibility = Visibility::Private;
        s
    };
    let mut method = make_symbol(
        "example.com/lib.hidden.Do",
        Kind::Method,
        Some("example.com/lib.hidden"),
    );
    method.signature = Some(Signature {
        params: vec![],
        returns: None,
        throws: vec![],
    });
    let old = make_snapshot(vec![hidden("example.com/lib.hidden"), method]);
    let new = make_snapshot(vec![]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_removed_function_reports_its_kind_name_namespace_and_package_as_facts() {
    let old = make_snapshot(vec![make_function("example.com/lib.New", &[], None)]);
    let new = make_snapshot(vec![]);
    let facts = &run("OBJECT_DECLARATION_REMOVED", &old, &new)[0].facts;
    assert_eq!(facts.code, Code::DeclarationRemoved);
    assert_eq!(facts.kind, "function");
    assert_eq!(facts.name, "New");
    assert_eq!(facts.namespace.as_deref(), Some("example.com/lib"));
    assert_eq!(facts.package.as_deref(), Some("example.com/lib"));
}
