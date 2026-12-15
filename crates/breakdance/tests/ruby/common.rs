//! Shared Ruby fixtures and the symbol lookup the integration tests use.

use breakdance::languages::ruby::parser::adapt_html;
use breakdance::model::{Snapshot, Symbol};

pub const RICH: &str = include_str!("../fixtures/ruby/samples/yard-html/Rich.html");
pub const UTIL: &str = include_str!("../fixtures/ruby/samples/yard-html/Util.html");
pub const REPORT_ERROR: &str = include_str!("../fixtures/ruby/samples/yard-html/ReportError.html");
pub const INNER: &str = include_str!("../fixtures/ruby/samples/yard-html/Outer/Inner.html");

/// Adapts the Rich and Util YARD pages into one snapshot.
pub fn html_snap() -> Snapshot {
    adapt_html(&[RICH, UTIL]).unwrap()
}

/// Returns the symbol with the given id, panicking when it is missing.
pub fn sym<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}
