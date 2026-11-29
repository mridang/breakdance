//! HTML tests for visibility: what a page states, what it leaves unknown, and which input formats are detected.

use crate::common::{RICH, SAMPLE, sym};
use super_ast::model::*;
use super_ast::ruby::parser::{adapt, adapt_html};

#[test]
fn html_visibility_is_read_from_the_page_not_from_absence() {
    const Z: &str = r##"<html><head><title>Class: Z (YARD 0.9.45)</title></head><body><div id="content">
<h1>Class: Z</h1>
<ul class="summary">
<li class="public "><span class="summary_signature"><a href="#a-instance_method">#a</a></span></li>
<li class="protected "><span class="summary_signature"><a href="#b-instance_method">#b</a></span></li>
<li><span class="summary_signature"><a href="#c-instance_method">#c</a></span></li>
</ul>
<div id="instance_method_details" class="method_details_list">
<div class="method_details"><h3 class="signature" id="a-instance_method"><strong>a</strong></h3></div>
<div class="method_details"><h3 class="signature" id="b-instance_method"><strong>b</strong></h3></div>
<div class="method_details"><h3 class="signature" id="c-instance_method"><strong>c</strong></h3></div>
<div class="method_details"><h3 class="signature" id="d-instance_method"><strong>d</strong> <span class="extras">private</span></h3></div>
</div>
</div></body></html>"##;
    let s = adapt_html(&[Z]).unwrap();
    assert_eq!(sym(&s, "Z#a").visibility, Visibility::Public);
    assert_eq!(sym(&s, "Z#b").visibility, Visibility::Protected);
    assert_eq!(sym(&s, "Z#c").visibility, Visibility::Unknown);
    assert_eq!(sym(&s, "Z#d").visibility, Visibility::Private);
}

#[test]
fn html_input_is_detected_and_needs_class_pages() {
    assert!(
        adapt_html(&[RICH])
            .unwrap()
            .source
            .tool
            .starts_with("yard html")
    );
    let e = adapt_html(&[
        "<html><head><title>Index</title></head><body><div id=\"content\"><h1>Index</h1></div></body></html>",
    ])
    .unwrap_err();
    assert!(
        e.to_string().contains("no YARD class or module pages"),
        "{e}"
    );
    assert!(adapt_html(&[]).is_err());
    let json = adapt(SAMPLE).unwrap();
    assert!(json.source.tool.starts_with("yard+rbs"));
}
