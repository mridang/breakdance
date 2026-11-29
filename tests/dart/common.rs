//! Shared fixtures and helpers for the Dart parser tests.

use super_ast::dart::parser::adapt_html;
use super_ast::model::*;

pub const CORE: &str = include_str!("../fixtures/dart/samples/testcontainers_core.api.json");

pub const FIX: &str = include_str!("../fixtures/dart/samples/fixture-features.json");

pub const LEAK: &str = include_str!("../fixtures/dart/samples/leakdemo.json");

pub const LIB: &str = "package:demo_lib/demo_lib.dart";

pub const H_INDEX: &str =
    include_str!("../fixtures/dart/samples/leakdemo-html/demo_lib/index.html");

pub const H_CLIENT: &str =
    include_str!("../fixtures/dart/samples/leakdemo-html/demo_lib/Client-class.html");

pub const H_RESPONSE: &str =
    include_str!("../fixtures/dart/samples/leakdemo-html/demo_lib/Response-class.html");

pub const H_TRANSPORT: &str =
    include_str!("../fixtures/dart/samples/leakdemo-html/demo_lib/Transport-class.html");

pub fn html_snap() -> Snapshot {
    adapt_html(&[H_INDEX, H_CLIENT, H_RESPONSE, H_TRANSPORT]).unwrap()
}

pub fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

pub fn ret_of<'a>(s: &'a Snapshot, id: &str) -> &'a TypeRef {
    get(s, id)
        .signature
        .as_ref()
        .unwrap()
        .returns
        .as_ref()
        .unwrap()
}

pub fn page(desc: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html><html><head><meta name="description" content="{desc}"></head><body>
<div class="package-name">demo_lib</div><ol><li class="self-crumb">demo_lib.dart</li></ol>
<div id="dartdoc-main-content" data-below-sidebar="demo_lib/">{body}</div></body></html>"#
    )
}

pub fn library(body: &str) -> String {
    page(
        "API docs for the demo_lib library, for the Dart programming language.",
        &format!(r#"<h1><span class="kind-library">demo_lib</span> library</h1>{body}"#),
    )
}

pub fn snap(pages: &[String]) -> Snapshot {
    let refs: Vec<&str> = pages.iter().map(String::as_str).collect();
    adapt_html(&refs).unwrap()
}

pub const API_DESC: &str =
    "API docs for the Api class from the demo_lib library, for the Dart programming language.";
