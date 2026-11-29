//! Input errors for malformed JSON and HTML.

use crate::common::*;
use super_ast::dart::parser::{adapt, adapt_html};
use super_ast::model::*;

#[test]
fn html_input_errors() {
    assert!(adapt_html(&[]).is_err());
    assert!(adapt_html(&["<html><body>hi</body></html>"]).is_err());
    assert!(adapt_html(&[H_CLIENT]).is_err());
}

#[test]
fn malformed_input_errors() {
    assert!(adapt("not json").is_err());
    assert!(adapt("[1]").is_err());
    assert!(adapt(r#"{"entry":"lib/x.dart"}"#).is_err());
}
