//! Shared fixtures and snapshot helpers for the Go integration tests.

use super_ast::languages::go::parser::adapt_html;
use super_ast::model::*;

pub const HTML_LIB: &str = include_str!("../fixtures/go/samples/leakdemo-html-real/lib.html");
pub const HTML_STORE: &str = include_str!("../fixtures/go/samples/leakdemo-html-real/store.html");
pub const LIB: &str = "example.com/lib";

/// Returns the symbol with the given id, panicking when it is missing.
pub fn find<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

/// Adapts the two pkg.go.dev HTML pages of the leak demo into a snapshot.
pub fn html_snap() -> Snapshot {
    adapt_html(&[HTML_LIB, HTML_STORE]).unwrap()
}
