//! Input errors for malformed HTML.

use crate::common::*;
use breakdance::languages::dart::parser::adapt_html;

#[test]
fn html_input_errors() {
    assert!(adapt_html(&[]).is_err());
    assert!(adapt_html(&["<html><body>hi</body></html>"]).is_err());
    assert!(adapt_html(&[H_CLIENT]).is_err());
}
