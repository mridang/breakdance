//! Property members of a phpDocumentor HTML page: the page's one type is not read as a native type.

use super::super::*;

/// A public property `$x` whose page signature shows the type `int`.
const TYPED: &str = r#"<article class="phpdocumentor-element -property -public">
<h4 class="phpdocumentor-element__name" id="property_x">$x<a
href="classes/Demo-Lib-P.html#property_x" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public</span> <span
class="phpdocumentor-signature__type">int</span> <span
class="phpdocumentor-signature__name">$x</span></code>
</article>"#;

#[test]
fn html_property_type_shown_on_the_page_is_not_a_native_type() {
    let page = class_page("Demo-Lib-P", "class", TYPED);
    let s = adapt_html(&[&page]).unwrap();
    assert!(sym(&s, "Demo\\Lib\\P::$x").ty.is_none());
}
