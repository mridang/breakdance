//! html parser tests: html_struct_fields_methods_and_impls,
//! html_reexports_of_external_items_are_other_symbols.

use crate::common::*;
use breakdance::languages::rust::adapt_html;
use breakdance::model::{Kind, Origin};
use serde_json::json;

#[test]
fn html_struct_fields_methods_and_impls() {
    let root = rd_page("mod crate", "demo - Rust", HTML_ROOT);
    let module = rd_page("mod", "demo::inner - Rust", "");
    let pt = rd_page("struct", "Pt in demo::inner - Rust", HTML_PT);
    let s = adapt_html(&[&root, &module, &pt]).unwrap();
    assert_eq!(s.package, "demo");
    assert_eq!(s.source.tool, "rustdoc-html");
    assert_eq!(s.source.tool_version.as_deref(), Some("1.96.0"));
    assert_eq!(get(&s, "demo").ext["crate_version"], "0.2.0");
    assert_eq!(get(&s, "demo::inner").kind, Kind::Package);
    let st = get(&s, "demo::inner::Pt");
    assert_eq!(
        (st.kind, st.parent.as_deref()),
        (Kind::Struct, Some("demo::inner"))
    );
    assert_eq!(st.ext["struct_kind"], "plain");
    assert_eq!(st.ext["has_stripped_fields"], true);
    assert_eq!(st.type_params[0].bounds[0].text, "Copy");
    assert_eq!(st.type_params[0].bounds[1].text, "'static");
    assert_eq!(st.supertypes[0].relation, "implements");
    assert_eq!(st.supertypes[0].ty.text, "Clone");
    assert_eq!(st.supertypes[0].ty.origin, Origin::Builtin);
    assert_eq!(st.ext["reexported_as"], json!(["demo::Renamed"]));
    let f = get(&s, "demo::inner::Pt.x");
    assert_eq!(
        (f.kind, f.ty.as_ref().unwrap().origin),
        (Kind::Field, Origin::TypeParam)
    );
    let m = get(&s, "demo::inner::Pt::get");
    assert_eq!(m.kind, Kind::Method);
    assert_eq!(m.docs.as_deref(), Some("Gets."));
    assert_eq!(m.ext["self_receiver"]["kind"], "ref");
    let sig = m.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "usize");
    assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
    assert_eq!(sig.returns.as_ref().unwrap().text, "T");
    assert_eq!(m.ext["impl_for"], "Pt<T>");
}

#[test]
fn html_reexports_of_external_items_are_other_symbols() {
    let root = rd_page("mod crate", "demo - Rust", HTML_ROOT);
    let pt = rd_page("struct", "Pt in demo::inner - Rust", HTML_PT);
    let s = adapt_html(&[&root, &pt]).unwrap();
    let c = get(&s, "demo::Clone");
    assert_eq!(c.kind, Kind::Other);
    assert_eq!(c.ext["reexport_of"], "core::clone::Clone");
}
