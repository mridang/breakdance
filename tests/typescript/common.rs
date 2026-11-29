//! Shared fixtures and snapshot helpers for the TypeScript integration tests.

use super_ast::model::*;
use super_ast::typescript::parser::adapt_html;

pub const PROBE: &str =
    include_str!("../fixtures/typescript/samples/typedoc-probe-all-constructs.json");

pub const ESLINT: &str =
    include_str!("../fixtures/typescript/samples/typedoc-eslint-defaults.json");

pub const LEAK_DEMO: &str = include_str!("../fixtures/typescript/samples/leakdemo.json");

pub fn sym<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("no symbol {id}"))
}

/// One `typedoc --html` declaration page: breadcrumb (`owner` above `name`), title, body.
pub fn html_page(owner: &[&str], name: &str, title: &str, body: &str) -> String {
    let mut crumbs: String = owner
        .iter()
        .map(|o| format!(r#"<li><a href="">{o}</a></li>"#))
        .collect();
    crumbs += &format!(r#"<li><a href="" aria-current="page">{name}</a></li>"#);
    format!(
        r#"<!DOCTYPE html><html><body><div class="col-content"><div class="tsd-page-title"><ul class="tsd-breadcrumb" aria-label="Breadcrumb">{crumbs}</ul><h1>{title}</h1></div>{body}</div></body></html>"#
    )
}

pub fn html_snapshot(pages: &[String]) -> Snapshot {
    let refs: Vec<&str> = pages.iter().map(String::as_str).collect();
    adapt_html(&refs).unwrap()
}
