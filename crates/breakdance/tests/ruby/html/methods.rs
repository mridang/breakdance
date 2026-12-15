//! HTML tests for methods: signatures from the heading, singleton and attribute members, and
//! visibility and alias entries.

use crate::common::{INNER, REPORT_ERROR, html_snap, sym};
use breakdance::languages::ruby::parser::adapt_html;
use breakdance::model::*;
use serde_json::json;

#[test]
fn html_method_signature_comes_from_heading_and_tags() {
    let s = html_snap();
    let g = sym(&s, "Rich#greet");
    assert_eq!(g.kind, Kind::Method);
    assert_eq!(g.docs.as_deref(), Some("Greets someone."));
    assert!(g.ext.contains_key("examples"));
    assert_eq!(g.ext["line"], json!(30));
    let sig = g.signature.as_ref().expect("signature");
    let p = |n: &str| sig.params.iter().find(|p| p.name == n).unwrap();
    assert_eq!(p("who").ty.as_ref().unwrap().text, "String");
    assert_eq!(p("loud").default.as_deref(), Some("false"));
    assert!(p("loud").optional);
    assert_eq!(p("times").default.as_deref(), Some("3"));
    assert_eq!(p("times").kind, ParamKind::KeywordOnly);
    assert_eq!(p("rest").kind, ParamKind::Variadic);
    assert_eq!(p("opts").kind, ParamKind::KeywordVariadic);
    assert_eq!(p("blk").kind, ParamKind::Block);
    assert_eq!(sig.returns.as_ref().unwrap().text, "String");
    let throws: Vec<&str> = sig.throws.iter().map(|t| t.text.as_str()).collect();
    assert_eq!(throws, ["ArgumentError"]);
}

#[test]
fn html_singleton_methods_attributes_and_internal_marks() {
    let s = html_snap();
    assert!(
        sym(&s, "Util.tool")
            .modifiers
            .contains(&"static".to_string())
    );
    assert_eq!(
        sym(&s, "Util.tool").docs.as_deref(),
        Some("Helper in a module.")
    );
    assert_eq!(sym(&s, "Rich#name").modifiers, vec!["readonly".to_string()]);
    assert!(sym(&s, "Rich#size").modifiers.is_empty(), "accessor");
    assert!(sym(&s, "Rich#internal_thing").internal, "@api private");
}

#[test]
fn html_reads_visibility_aliases_writers_and_see_tags() {
    let s = adapt_html(&[INNER]).unwrap();
    assert_eq!(
        sym(&s, "Outer::Inner#guard").visibility,
        Visibility::Protected
    );
    assert_eq!(sym(&s, "Outer::Inner#hide").visibility, Visibility::Private);
    assert_eq!(sym(&s, "Outer::Inner#fresh").visibility, Visibility::Public);
    assert_eq!(
        sym(&s, "Outer::Inner#stale").ext["alias_of"],
        json!("fresh")
    );
    assert_eq!(
        sym(&s, "Outer::Inner#wonly").modifiers,
        vec!["writeonly".to_string()]
    );
    assert!(
        sym(&s, "Outer::Inner.registry")
            .modifiers
            .contains(&"static".to_string())
    );
    assert!(sym(&s, "Outer::Inner#old").deprecated.is_some());
    let old = sym(&s, "Outer::Inner#old").signature.as_ref().unwrap();
    assert_eq!(old.params[1].default.as_deref(), Some("[1, 2]"));
    assert_eq!(old.params[2].name, "c");
    assert_eq!(old.params[2].default.as_deref(), Some("{x: 1}"));
    assert_eq!(
        sym(&s, "Outer::Inner").annotations,
        vec!["@see Other".to_string(), "@note Careful".to_string()]
    );
    let build = sym(&s, "Outer::Inner.build").signature.as_ref().unwrap();
    assert!(build.returns.as_ref().unwrap().text.contains("Array"));
}

#[test]
fn html_reads_a_predicate_method_as_public_though_its_summary_link_is_escaped() {
    let s = adapt_html(&[REPORT_ERROR]).unwrap();
    let valid = sym(&s, "ReportError#valid?");
    assert_eq!(valid.visibility, Visibility::Public);
    assert_eq!(valid.location.as_ref().and_then(|l| l.line), Some(9));
}
