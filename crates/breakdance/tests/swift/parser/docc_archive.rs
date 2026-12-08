//! Parser-level Swift tests: DocC's archive render JSON through the public adapter entry point.

use crate::common::*;
use breakdance::languages::swift::parser::adapt_json;

const MODULE: &str = include_str!("../../fixtures/swift/samples/docc_archive/demolib.json");
const CLIENT: &str = include_str!("../../fixtures/swift/samples/docc_archive/client.json");
const FETCH: &str = include_str!("../../fixtures/swift/samples/docc_archive/fetch().json");

#[test]
fn archive_documents_read_their_symbols() {
    let s = adapt_json(&[MODULE, CLIENT, FETCH]).unwrap();
    assert_eq!(
        s.symbols.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        ["DemoLib.Client", "DemoLib.Client.fetch()"]
    );
}

#[test]
fn archive_snapshots_name_the_archive_as_their_tool() {
    let s = adapt_json(&[MODULE, CLIENT]).unwrap();
    assert_eq!(s.source.tool, "docc-archive");
}

#[test]
fn archive_documents_are_refused_alongside_rendered_html() {
    let html = docc_page("lib/tag", &["Lib"], "Structure", "Tag", "", "");
    assert!(adapt_json(&[MODULE, &html]).is_err());
}

#[test]
fn json_that_is_not_a_render_document_documents_nothing() {
    assert!(adapt_json(&[r#"{"symbols": []}"#]).is_err());
}
