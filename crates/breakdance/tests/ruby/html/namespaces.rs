//! HTML tests for namespaces: fields, notes, constants and the list of what the pages lack.

use crate::common::{REPORT_ERROR, html_snap, sym};
use breakdance::languages::ruby::parser::adapt_html;
use breakdance::model::*;
use serde_json::json;

#[test]
fn html_reads_namespaces_with_their_fields_and_notes() {
    let s = html_snap();
    assert_eq!(s.source.tool, "yard html (yard 0.9.45)");
    assert_eq!(s.source.tool_version.as_deref(), Some("0.9.45"));
    let rich = sym(&s, "Rich");
    assert_eq!(rich.kind, Kind::Class);
    assert_eq!(rich.docs.as_deref(), Some("A rich class."));
    assert_eq!(
        rich.deprecated.as_ref().and_then(|d| d.message.as_deref()),
        Some("Use Other instead.")
    );
    assert!(
        rich.supertypes
            .iter()
            .any(|t| t.relation == "extends" && t.ty.text == "Base")
    );
    assert!(
        rich.supertypes
            .iter()
            .any(|t| t.relation == "includes" && t.ty.text == "Util")
    );
    assert_eq!(rich.ext["file"], json!("lib/rich.rb"));
    assert_eq!(sym(&s, "Util").kind, Kind::Mixin);
    assert_eq!(
        sym(&s, "Rich::MAX").value.as_deref(),
        Some("10"),
        "constant value"
    );
    assert_eq!(sym(&s, "Rich::MAX").docs.as_deref(), Some("The limit."));
}

#[test]
fn html_lists_what_the_pages_lack() {
    let s = html_snap();
    assert_eq!(
        sym(&s, "Rich").ext["html_lacks"],
        json!(["line", "rbs_declaration"])
    );
    assert_eq!(
        sym(&s, "Rich#greet").ext["html_lacks"],
        json!(["rbs_signature", "rbs_overloads"])
    );
    assert_eq!(sym(&s, "Rich::MAX").ext["html_lacks"], json!(["rbs_type"]));
    assert!(s.unresolved.iter().any(|u| u.reason.contains("no RBS")));
    assert!(
        s.unresolved
            .iter()
            .any(|u| u.reason.contains("--protected --private"))
    );
}

#[test]
fn html_reads_the_page_of_an_exception_class_as_a_class() {
    let s = adapt_html(&[REPORT_ERROR]).unwrap();
    let error = sym(&s, "ReportError");
    assert_eq!(error.kind, Kind::Class);
    assert_eq!(
        error.docs.as_deref(),
        Some("Raised when a report is broken.")
    );
}
