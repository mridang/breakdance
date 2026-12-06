//! The interface page of the shapes sample: members, signatures, docs and deprecation.

use crate::common::*;
use crate::html_pages::shapes;
use breakdance::languages::java::parser::adapt_html;
use breakdance::model::*;

#[test]
fn interface_page_reads_members_signatures_and_docs() {
    let page = shapes();
    let s = adapt_html(&[&page]).unwrap();
    assert_eq!(s.source.tool, "javadoc-html");
    assert_eq!(s.package, "demo");
    let i = get(&s, "demo.Shapes");
    assert_eq!(i.kind, Kind::Interface);
    assert_eq!(i.visibility, Visibility::Public);
    assert_eq!(i.modifiers, vec!["abstract"]);
    assert_eq!(i.type_params[0].name, "T");
    assert_eq!(i.type_params[0].bounds[0].text, "java.lang.Comparable<T>");
    assert_eq!(i.supertypes[0].relation, "extends");
    assert_eq!(i.supertypes[0].ty.text, "java.lang.Iterable<T>");
    assert_eq!(i.supertypes[1].ty.text, "java.io.Serializable");
    assert_eq!(i.annotations, vec!["@java.lang.FunctionalInterface"]);
    assert_eq!(
        i.docs.as_deref(),
        Some("A shape API.\n@param <T> the element type")
    );
    assert!(omits(i).contains(&"internal_tags".to_string()));

    let area = get(&s, "demo.Shapes#area(double)");
    assert_eq!(area.visibility, Visibility::Public);
    assert_eq!(area.modifiers, vec!["abstract"]);
    let sig = area.signature.as_ref().unwrap();
    assert_eq!(sig.returns.as_ref().unwrap().text, "double");
    assert_eq!(sig.throws[0].text, "java.io.IOException");
    let docs = area.docs.as_deref().unwrap();
    assert!(docs.contains("@return the area"));
    assert!(docs.contains("@throws java.io.IOException on failure"));

    let all = get(&s, "demo.Shapes#all(java.lang.String[])");
    assert_eq!(all.modifiers, vec!["default"]);
    let names = &all.signature.as_ref().unwrap().params[0];
    assert_eq!(names.kind, ParamKind::Variadic);
    assert_eq!(names.ty.as_ref().unwrap().text, "java.lang.String[]");
    let ret = all.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(ret.args[0].origin, Origin::TypeParam);

    let old = get(&s, "demo.Shapes#old()");
    let dep = old.deprecated.as_ref().unwrap();
    assert!(dep.for_removal);
    assert_eq!(dep.since.as_deref(), Some("2.0"));
    assert_eq!(
        old.annotations,
        vec!["@java.lang.Deprecated(since=\"2.0\", forRemoval=true)"]
    );
}
