//! TypeScript parser tests: html routing.

use crate::common::*;
use breakdance::languages::typescript::parser::adapt_html;

#[test]
fn html_internal_tag_and_function_location() {
    let page = html_page(
        &[],
        "hidden",
        "Function hidden",
        r##"<section class="tsd-panel"><ul class="tsd-signatures"><li>
<div class="tsd-signature">hidden(): void</div>
<div class="tsd-description"><code class="tsd-tag">Internal</code>
<aside class="tsd-sources"><ul><li
>Defined in src/lib/hidden.ts:12</li></ul></aside></div></li></ul></section>"##,
    );
    let class = html_page(
        &[],
        "Hidden",
        r#"Class Hidden<code class="tsd-tag">Internal</code>"#,
        "",
    );
    let s = html_snapshot(&[page, class]);
    let h = sym(&s, "hidden()");
    assert!(h.internal);
    assert_eq!(h.annotations, vec!["@internal"]);
    let l = h.location.as_ref().unwrap();
    assert_eq!((l.file.as_str(), l.line), ("src/lib/hidden.ts", Some(12)));
    let class = sym(&s, "Hidden");
    assert!(class.internal && class.annotations == ["@internal"]);
}

#[test]
fn html_input_needs_declaration_pages() {
    let page = html_page(&[], "Shape", "Interface Shape", "");
    let s = adapt_html(&[page.as_str()]).unwrap();
    assert_eq!(s.language, "typescript");
    assert_eq!(s.source.tool, "typedoc");
    let e = adapt_html(&["<html><body>nothing</body></html>"]).unwrap_err();
    assert!(e.to_string().contains("typedoc --html"), "{e}");
}
