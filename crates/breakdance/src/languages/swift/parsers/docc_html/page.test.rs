//! Unit tests for `page`, kept beside the private code they check.

use super::*;

/// A page of the structure `S` in the module `M`, with `extra` in its body.
fn page(extra: &str) -> String {
    format!(
        "<html><head><meta property='og:url' content='https://x/documentation/m/s'></head>\
        <body><main><div class='topictitle'><span class='eyebrow'>Structure</span>\
        <h1 class='title'>S</h1></div><div class='hierarchy-item'><a class='parent'>M</a></div>\
        {extra}</main></body></html>"
    )
}

#[test]
/// A symbol page reads as one page with its kind and its path.
fn a_symbol_page_reads_as_one_page() {
    let read = DocPage::read(&page("")).expect("a symbol page");
    assert_eq!(read.kind(), "swift.struct");
    assert_eq!(read.id(), "M.S");
    assert_eq!(read.key(), "M/S");
    assert_eq!(read.url(), "m/s");
}

#[test]
/// A page that documents neither a symbol nor a module reads as nothing.
fn a_page_without_a_symbol_reads_as_nothing() {
    assert!(DocPage::read("<p>x</p>").is_none());
}

#[test]
/// A member's title loses the container prefix it carries, and the name stays whole.
fn a_member_title_drops_its_container_prefix() {
    let ancestors = ["Lib".to_string(), "Mode".to_string()];
    assert_eq!(
        DocPage::canonical(&ancestors, "Mode.fast"),
        ["Lib", "Mode", "fast"]
    );
    assert_eq!(DocPage::canonical(&ancestors[..1], "...<"), ["Lib", "...<"]);
    assert_eq!(DocPage::canonical(&[], "Lib"), ["Lib"]);
}

#[test]
/// A URL key is the lowercase, percent-decoded path below `documentation/`.
fn a_url_key_is_the_decoded_lowercase_path_below_documentation() {
    let key = DocPage::url_key("https://x/documentation/Lib/Mode%28%29/?x=1#y");
    assert_eq!(key.as_deref(), Some("lib/mode()"));
    assert!(DocPage::url_key("https://x/elsewhere").is_none());
}

#[test]
/// A malformed escape is kept as written.
fn a_malformed_escape_is_kept_as_written() {
    let key = DocPage::url_key("/documentation/a%zz%2");
    assert_eq!(key.as_deref(), Some("a%zz%2"));
}

#[test]
/// A platform reads its domain and version, and one without a numeric version is skipped.
fn platforms_read_their_domain_and_version() {
    let read = DocPage::read(&page(
        "<div class='availability'><span class='platform'>macOS 12.5+</span>\
        <span class='platform'>macOS beta</span></div>",
    ))
    .expect("a symbol page");
    assert_eq!(
        read.availability(),
        [json!({"domain": "macOS", "introduced": {"major": 12, "minor": 5}})]
    );
}

#[test]
/// The prose is the abstract and the body paragraphs, leaving out those in a list or an aside.
fn the_prose_leaves_out_lists_and_asides() {
    let read = DocPage::read(&page(
        "<div class='abstract'>Lead.</div><div class='primary-content'><div class='content'>\
        <p>One.</p><p></p><dl><dd><p>No.</p></dd></dl><aside><p>No.</p></aside></div></div>",
    ))
    .expect("a symbol page");
    assert_eq!(read.docs().as_deref(), Some("Lead.\nOne."));
}

#[test]
/// The declaration reads as tokens, with untagged text as plain text.
fn the_declaration_reads_as_tokens() {
    let read = DocPage::read(&page(
        "<section class='declaration'><pre class='source'><code>\
        <span class='token-keyword'>struct</span> <span class='token-identifier'>S</span>\
        </code></pre></section>",
    ))
    .expect("a symbol page");
    let fragments = read.decl().fragments();
    assert_eq!(fragments[1], json!({"kind": "text", "spelling": " "}));
    assert_eq!(read.decl().text(), "struct S");
}

#[test]
/// Only the two relationship sections give supertypes, each entry with its link.
fn supertypes_come_from_the_two_relationship_sections() {
    let read = DocPage::read(&page(
        "<section class='contenttable-section'><h3 class='contenttable-title'>Conforms To</h3>\
        <ul><li class='relationships-item'><a href='/documentation/m/p'>P</a></li></ul></section>\
        <section class='contenttable-section'><h3 class='contenttable-title'>Topics</h3>\
        <ul><li class='relationships-item'>X</li></ul></section>",
    ))
    .expect("a symbol page");
    assert_eq!(
        read.supertypes(),
        [("conformsTo", Some("m/p".to_string()), "P")]
    );
}

#[test]
/// An unknown token class is plain text, and an element with no token class is walked through.
fn token_classes_name_the_kind() {
    assert_eq!(Token::class("token-keyword x"), Some("keyword"));
    assert_eq!(Token::class("token-other"), Some("text"));
    assert_eq!(Token::class("wrapper"), None);
}

/// The location the source link `href` of a page gives.
fn located(href: &str) -> Option<(String, Option<u32>)> {
    let link = format!("<a class='declaration-source-link' href='{href}'>S.swift</a>");
    let read = DocPage::read(&page(&link)).expect("a symbol page");
    read.location().map(|l| (l.file, l.line))
}

#[test]
/// A source link gives the file from the first `Sources` directory on, and its fragment's line.
fn a_source_link_gives_the_file_and_line() {
    let file = |line| Some(("Sources/M/S.swift".to_string(), line));
    assert_eq!(
        located("https://h/o/r/blob/main/Sources/M/S.swift#L12"),
        file(Some(12))
    );
    assert_eq!(
        located("https://h/o/r/-/blob/v1/Sources/M/S.swift#L7-9"),
        file(Some(7))
    );
    assert_eq!(
        located("https://h/o/r/src/v1/Sources/M/S.swift?at=v1"),
        file(None)
    );
}

#[test]
/// A link outside `Sources`, or to no Swift file, and a page without a link, give no location.
fn a_page_without_a_usable_link_has_no_location() {
    assert_eq!(located("https://h/o/r/blob/main/Tests/M/S.swift#L2"), None);
    assert_eq!(located("https://h/o/r/blob/main/Sources/M/README.md"), None);
    let read = DocPage::read(&page("")).expect("a symbol page");
    assert_eq!(read.location(), None);
}
