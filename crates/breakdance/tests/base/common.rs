//! Shared HTML fixture for the base layer tests.

pub const PAGE: &str = r#"<html><head><title> one   two </title></head><body>
<h3 id="A" data-kind="function">func A</h3>
<h3 id="B" data-kind="type">type B</h3>
<p class="note wide">hello</p></body></html>"#;
