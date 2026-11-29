//! Shared Ruby fixtures and the symbol lookup the integration tests use.

use super_ast::model::{Snapshot, Symbol};
use super_ast::ruby::parser::adapt_html;

pub const SAMPLE: &str = include_str!("../fixtures/ruby/samples/api.json");
pub const RICH: &str = include_str!("../fixtures/ruby/samples/yard-html/Rich.html");
pub const UTIL: &str = include_str!("../fixtures/ruby/samples/yard-html/Util.html");
pub const INNER: &str = include_str!("../fixtures/ruby/samples/yard-html/Outer/Inner.html");
pub const LEAK: &str = include_str!("../fixtures/ruby/samples/leakdemo.json");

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
