//! Parser tests for the .NET adapter.

use crate::common::parser::*;
use breakdance::languages::dotnet::parser::adapt_html;

#[test]
fn html_skips_namespace_pages_and_fails_without_a_type() {
    let namespace = r#"<html><body><article class="content wrap" data-uid="Lib">
<h1 id="n" data-uid="Lib" class="text-break">Namespace Lib</h1></article></body></html>"#;
    let e = adapt_html(&[namespace]).unwrap_err();
    assert!(e.to_string().contains("no DocFX type page"), "{e}");
    assert!(adapt_html(&[]).is_err());

    let class = type_page("Class", "Widget", "Lib.Widget", "public class Widget", "");
    let s = html_snapshot(&[namespace, &class]);
    assert_eq!(s.symbols.len(), 1);
    assert_eq!(s.symbols[0].id, "Lib.Widget");
}

#[test]
fn html_member_in_a_section_not_read_is_reported_not_dropped() {
    let body = format!(
        "<h3 id=\"explicit-interface-implementations\">Explicit</h3>{}",
        member_block("Lib.Widget.Lib#IThing#Run", "void IThing.Run()"),
    );
    let page = type_page(
        "Class",
        "Widget",
        "Lib.Widget",
        "public class Widget",
        &body,
    );
    let s = html_snapshot(&[&page]);
    assert!(s.symbols.iter().all(|x| !x.id.contains("Run")));
    assert!(s.unresolved.iter().any(|u| {
        u.symbol.as_deref() == Some("Lib.Widget.Lib#IThing#Run")
            && u.reason.contains("section not read")
    }));
}
