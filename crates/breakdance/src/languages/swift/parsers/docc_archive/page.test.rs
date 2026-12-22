//! Unit tests for `page`, kept beside the private code they check.

use super::*;
use serde_json::json;

/// A symbol document: a method `fast()` in `Mode` in the module `Lib`, which conforms to `Proto`.
const METHOD: &str = r#"{
  "identifier": {"url": "doc://Lib/documentation/Lib/Mode/fast()", "interfaceLanguage": "swift"},
  "metadata": {"title": "fast()", "roleHeading": "Instance Method", "role": "symbol",
    "symbolKind": "method", "required": true,
    "platforms": [{"name": "macOS", "introducedAt": "12.0", "deprecated": false}]},
  "hierarchy": {"paths": [["doc://Lib/documentation/Lib", "doc://Lib/documentation/Lib/Mode"]]},
  "references": {
    "doc://Lib/documentation/Lib": {"title": "Lib", "url": "/documentation/lib"},
    "doc://Lib/documentation/Lib/Mode": {"title": "Mode", "url": "/documentation/lib/mode"},
    "doc://Lib/documentation/Lib/Proto": {"title": "Proto", "url": "/documentation/lib/proto"}
  },
  "abstract": [{"type": "text", "text": "Runs "}, {"type": "codeVoice", "code": "fast"}],
  "primaryContentSections": [
    {"kind": "declarations", "declarations": [{"languages": ["swift"], "tokens": [
      {"kind": "keyword", "text": "func"}, {"kind": "text", "text": " "},
      {"kind": "identifier", "text": "fast"}, {"kind": "text", "text": "() -> "},
      {"kind": "typeIdentifier", "text": "Int", "preciseIdentifier": "s:Si"}]}]},
    {"kind": "content", "content": [
      {"type": "heading", "text": "Discussion", "level": 2},
      {"type": "paragraph", "inlineContent": [{"type": "text", "text": "Fast."}]}]}
  ],
  "relationshipsSections": [
    {"type": "conformsTo", "identifiers": ["doc://Lib/documentation/Lib/Proto"]}
  ]
}"#;

/// A module document, with no hierarchy and no declaration.
const MODULE: &str = r#"{
  "identifier": {"url": "doc://Lib/documentation/Lib", "interfaceLanguage": "swift"},
  "metadata": {"title": "Lib", "roleHeading": "Framework", "role": "collection", "symbolKind": "module"},
  "hierarchy": {"paths": []},
  "primaryContentSections": []
}"#;

#[test]
/// A render document is detected by its identifier and its metadata.
fn a_render_document_is_detected() {
    assert!(is_render(METHOD));
    assert!(!is_render("<html><body></body></html>"));
    assert!(!is_render(r#"{"symbols": []}"#));
}

#[test]
/// A symbol document reads as one page, with its kind, its path and its URL key.
fn a_symbol_document_reads_as_one_page() {
    let page = read(METHOD).expect("a symbol document");
    assert_eq!(page.kind(), "swift.method");
    assert_eq!(page.id(), "Lib.Mode.fast()");
    assert_eq!(page.key(), "Lib/Mode/fast()");
    assert_eq!(page.url(), "lib/mode/fast()");
}

#[test]
/// The declaration is the first Swift declaration, and its tokens spell it.
fn the_declaration_reads_from_the_tokens() {
    let page = read(METHOD).expect("a symbol document");
    assert_eq!(page.decl().text(), "func fast() -> Int");
}

#[test]
/// A module document reads as the module, which has no path below it.
fn a_module_document_reads_as_the_module() {
    let page = read(MODULE).expect("a module document");
    assert!(page.is_module());
    assert_eq!(page.module(), "Lib");
}

#[test]
/// An article reads as nothing, since it documents no symbol and no module.
fn an_article_document_reads_as_nothing() {
    let article = r#"{"identifier": {"url": "doc://Lib/documentation/Lib/guide"},
        "metadata": {"title": "Guide", "roleHeading": "Article", "role": "article"}}"#;
    assert!(read(article).is_none());
}

#[test]
/// The prose is the abstract, then the top-level paragraphs, with code spans kept as written.
fn the_prose_is_the_abstract_then_the_paragraphs() {
    let page = read(METHOD).expect("a symbol document");
    assert_eq!(page.docs().as_deref(), Some("Runs fast\nFast."));
}

#[test]
/// A platform with its version becomes an availability entry, and a required symbol a requirement.
fn platforms_and_requirements_come_from_the_metadata() {
    let page = read(METHOD).expect("a symbol document");
    assert_eq!(
        page.availability(),
        [json!({"domain": "macOS", "introduced": {"major": 12, "minor": 0}})]
    );
    assert_eq!(page.requirement(), Some("requirementOf"));
}

#[test]
/// A conformance links to the page its identifier names, and keeps the page's title.
fn a_conformance_links_to_its_page() {
    let page = read(METHOD).expect("a symbol document");
    assert_eq!(
        page.supertypes(),
        [("conformsTo", Some("lib/proto".to_string()), "Proto")]
    );
}

#[test]
/// The symbol record names the page with the archive's key scheme.
fn the_record_keys_the_page_with_the_archive_scheme() {
    let page = read(METHOD).expect("a symbol document");
    assert_eq!(
        page.record()["identifier"]["precise"],
        "json:Lib/Mode/fast()"
    );
}

#[test]
fn the_remote_source_of_the_metadata_gives_the_location() {
    let json = r#"{"identifier":{"url":"doc://M/documentation/M/S"},"metadata":{
"roleHeading":"Structure","title":"S","remoteSource":{"fileName":"S.swift",
"url":"https://github.com/o/r/blob/main/pkg/Sources/M/S.swift#L4"}}}"#;
    let location = read(json).unwrap().location().unwrap();
    assert_eq!(
        (location.file.as_str(), location.line, location.linked),
        ("pkg/Sources/M/S.swift", Some(4), true)
    );
}

#[test]
/// The platforms keep the versions they start at and the ones the symbol is unavailable on, and
/// the constraints of a member's extension are joined into one sentence.
fn platforms_and_extension_constraints_are_read() {
    let doc = json!({
        "identifier": {"url": "doc://Lib/documentation/Lib/Box/same()"},
        "metadata": {
            "title": "same()", "roleHeading": "Instance Method",
            "platforms": [
                {"name": "macOS", "introducedAt": "14.0", "unavailable": false},
                {"name": "tvOS", "unavailable": true}
            ],
            "conformance": {"constraints": [
                {"type": "codeVoice", "code": "Element"},
                {"type": "text", "text": " conforms to "},
                {"type": "codeVoice", "code": "Equatable"},
                {"type": "text", "text": "."}
            ]}
        },
        "hierarchy": {"paths": [["doc://Lib/documentation/Lib", "doc://Lib/documentation/Lib/Box"]]},
        "primaryContentSections": []
    });
    let page = read(&doc.to_string()).expect("a page");
    assert_eq!(page.constraints(), Some("Element conforms to Equatable."));
    let domains: Vec<serde_json::Value> = page.availability();
    assert_eq!(domains[0]["domain"], "macOS");
    assert_eq!(domains[1]["isUnconditionallyUnavailable"], true);
}
