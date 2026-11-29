//! Shared fixtures and snapshot helpers for the Go integration tests.

use super_ast::go::parser::{adapt, adapt_html};
use super_ast::model::*;

pub const SAMPLE: &str = include_str!("../fixtures/go/samples/zitadel-go-subset.json");
pub const LEAK: &str = include_str!("../fixtures/go/samples/leakdemo.json");
pub const M: &str = "github.com/zitadel/zitadel-go/v3";
pub const HTML_LIB: &str = include_str!("../fixtures/go/samples/leakdemo-html-real/lib.html");
pub const HTML_STORE: &str = include_str!("../fixtures/go/samples/leakdemo-html-real/store.html");
pub const LIB: &str = "example.com/lib";

/// Adapts the zitadel JSON sample into a snapshot.
pub fn snap() -> Snapshot {
    adapt(SAMPLE).unwrap()
}

/// Returns the symbol with the given id, panicking when it is missing.
pub fn find<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

/// Counts the symbols of one kind in a snapshot.
pub fn count(s: &Snapshot, k: Kind) -> usize {
    s.symbols.iter().filter(|x| x.kind == k).count()
}

/// Adapts the two pkg.go.dev HTML pages of the leak demo into a snapshot.
pub fn html_snap() -> Snapshot {
    adapt_html(&[HTML_LIB, HTML_STORE]).unwrap()
}
