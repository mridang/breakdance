//! Unit tests for `item_page`, kept beside the code they check.

use crate::languages::rust::adapt_html;

const CRATE: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>demo - Rust</title></head><body class="rustdoc mod crate">"#,
    r#"<main><section id="main-content" class="content"></section></main>"#,
    r#"</body></html>"#
);

#[test]
fn an_attribute_div_in_the_declaration_is_read_as_an_annotation() {
    let kind = r#"<!DOCTYPE html><html><head><meta name="generator"
    content="rustdoc"><title>Kind in demo - Rust</title></head><body
    class="rustdoc enum"><main><section id="main-content" class="content"><pre
    class="rust item-decl"><code><div class="code-attribute">#[non_exhaustive]</div>pub enum Kind {
    A,
}</code></pre></section></main></body></html>"#;
    let s = adapt_html(&[CRATE, kind]).unwrap();
    let k = s.symbols.iter().find(|x| x.id == "demo::Kind").unwrap();
    assert!(k.modifiers.iter().any(|m| m == "non_exhaustive"));
    assert!(k.annotations.iter().any(|a| a == "non_exhaustive"));
}
