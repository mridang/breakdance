//! Abstract methods added to a public interface or abstract class, and elements added to an
//! annotation type.

use super::builders::*;
use super::support::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::annotation_element_added::AnnotationElementAdded;
use breakdance::languages::java::rules::class_requirement_added::ClassRequirementAdded;
use breakdance::languages::java::rules::interface_method_added::InterfaceMethodAdded;

#[test]
fn an_abstract_method_added_to_a_public_interface_is_reported_on_the_interface() {
    let interface = |with_method: bool| {
        let mut out = vec![sym("p.I", "interface", "public", None, &[])];
        if with_method {
            out.push(sym(
                "p.I#m()",
                "method",
                "public",
                Some("p.I"),
                &["abstract"],
            ));
        }
        out
    };
    let old = snapshot(interface(false));
    let new = snapshot(interface(true));
    assert_eq!(reported(&run(&InterfaceMethodAdded, &old, &new)), ["p.I"]);
}

#[test]
fn an_abstract_method_added_to_an_interface_is_breaking() {
    let old = snapshot(vec![sym("p.I", "interface", "public", None, &[])]);
    let new = snapshot(vec![
        sym("p.I", "interface", "public", None, &[]),
        sym("p.I#m()", "method", "public", Some("p.I"), &["abstract"]),
    ]);
    let found = run(&InterfaceMethodAdded, &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Breaking);
}

#[test]
fn a_default_method_added_to_an_interface_is_not_reported() {
    let old = snapshot(vec![sym("p.I", "interface", "public", None, &[])]);
    let new = snapshot(vec![
        sym("p.I", "interface", "public", None, &[]),
        sym("p.I#m()", "method", "public", Some("p.I"), &["default"]),
    ]);
    assert!(run(&InterfaceMethodAdded, &old, &new).is_empty());
}

#[test]
fn an_abstract_method_added_to_an_abstract_class_is_reported_on_the_class() {
    let abstract_class = |with_method: bool| {
        let mut out = vec![sym(C, "class", "public", None, &["abstract"])];
        if with_method {
            out.push(method("p.C#m()", "public", &["abstract"]));
        }
        out
    };
    let old = snapshot(abstract_class(false));
    let new = snapshot(abstract_class(true));
    assert_eq!(reported(&run(&ClassRequirementAdded, &old, &new)), [C]);
}

#[test]
fn a_required_element_added_to_a_public_annotation_is_reported_on_the_annotation() {
    let annotation = |with_element: bool| {
        let mut out = vec![
            sym("p.A", "annotation", "public", None, &[]),
            with_value(
                sym(
                    "p.A#priority()",
                    "method",
                    "public",
                    Some("p.A"),
                    &["abstract"],
                ),
                "0",
            ),
        ];
        if with_element {
            out.push(sym(
                "p.A#name()",
                "method",
                "public",
                Some("p.A"),
                &["abstract"],
            ));
        }
        out
    };
    let old = snapshot(annotation(false));
    let new = snapshot(annotation(true));
    assert_eq!(reported(&run(&AnnotationElementAdded, &old, &new)), ["p.A"]);
}

#[test]
fn an_element_with_a_default_added_to_an_annotation_is_not_reported() {
    let annotation = |with_element: bool| {
        let mut out = vec![sym("p.A", "annotation", "public", None, &[])];
        if with_element {
            out.push(with_value(
                sym("p.A#name()", "method", "public", Some("p.A"), &["abstract"]),
                "\"\"",
            ));
        }
        out
    };
    let old = snapshot(annotation(false));
    let new = snapshot(annotation(true));
    assert!(run(&AnnotationElementAdded, &old, &new).is_empty());
}

#[test]
fn an_abstract_method_added_to_an_interface_reports_the_method_as_the_member() {
    let old = snapshot(vec![sym("p.I", "interface", "public", None, &[])]);
    let new = snapshot(vec![
        sym("p.I", "interface", "public", None, &[]),
        sym("p.I#m()", "method", "public", Some("p.I"), &["abstract"]),
    ]);
    let found = run(&InterfaceMethodAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::MemberRequirementAdded);
    assert_eq!(facts.owner.as_deref(), Some("p.I"));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "m");
}

#[test]
fn an_abstract_method_added_to_an_abstract_class_reports_the_method_as_the_member() {
    let old = snapshot(vec![class(C, "public", &["abstract"])]);
    let new = snapshot(vec![
        class(C, "public", &["abstract"]),
        method("p.C#m()", "public", &["abstract"]),
    ]);
    let found = run(&ClassRequirementAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::MemberRequirementAdded);
    assert_eq!(facts.owner.as_deref(), Some(C));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "m");
}

#[test]
fn a_required_element_added_to_an_annotation_reports_the_element() {
    let old = snapshot(vec![
        sym("p.A", "annotation", "public", None, &[]),
        with_value(
            sym(
                "p.A#priority()",
                "method",
                "public",
                Some("p.A"),
                &["abstract"],
            ),
            "0",
        ),
    ]);
    let new = snapshot(vec![
        sym("p.A", "annotation", "public", None, &[]),
        with_value(
            sym(
                "p.A#priority()",
                "method",
                "public",
                Some("p.A"),
                &["abstract"],
            ),
            "0",
        ),
        sym("p.A#name()", "method", "public", Some("p.A"), &["abstract"]),
    ]);
    let found = run(&AnnotationElementAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::MemberAdded);
    assert_eq!(facts.owner.as_deref(), Some("p.A"));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "name");
}

fn element(id: &str, default: Option<&str>) -> serde_json::Value {
    let e = sym(id, "method", "public", Some("p.A"), &["abstract"]);
    default.map_or(e.clone(), |d| with_value(e, d))
}

#[test]
fn an_element_that_loses_its_default_is_reported_beside_a_new_required_element() {
    let old = snapshot(vec![
        sym("p.A", "annotation", "public", None, &[]),
        element("p.A#d()", Some("\"x\"")),
    ]);
    let new = snapshot(vec![
        sym("p.A", "annotation", "public", None, &[]),
        element("p.A#d()", None),
        element("p.A#n()", None),
    ]);
    let found = run_all(&old, &new);
    assert!(found.contains(&(
        "ANNOTATION_ELEMENT_DEFAULT_REMOVED".into(),
        "p.A#d()".into()
    )));
}

#[test]
fn an_element_whose_default_changes_is_not_a_removed_default() {
    use breakdance::languages::java::rules::annotation_element_default_removed::AnnotationElementDefaultRemoved;
    let at = |d: &str| {
        snapshot(vec![
            sym("p.A", "annotation", "public", None, &[]),
            element("p.A#d()", Some(d)),
        ])
    };
    assert!(run(&AnnotationElementDefaultRemoved, &at("\"x\""), &at("\"y\"")).is_empty());
}

#[test]
fn an_interface_method_whose_parameters_change_is_not_a_requirement_added() {
    let old = snapshot(vec![
        sym("p.I", "interface", "public", None, &[]),
        sym("p.I#m(int)", "method", "public", Some("p.I"), &["abstract"]),
    ]);
    let new = snapshot(vec![
        sym("p.I", "interface", "public", None, &[]),
        sym(
            "p.I#m(String)",
            "method",
            "public",
            Some("p.I"),
            &["abstract"],
        ),
    ]);
    assert!(run(&InterfaceMethodAdded, &old, &new).is_empty());
}

#[test]
fn an_overload_added_beside_the_old_interface_method_is_still_reported() {
    let old = snapshot(vec![
        sym("p.I", "interface", "public", None, &[]),
        sym("p.I#m(int)", "method", "public", Some("p.I"), &["abstract"]),
    ]);
    let new = snapshot(vec![
        sym("p.I", "interface", "public", None, &[]),
        sym("p.I#m(int)", "method", "public", Some("p.I"), &["abstract"]),
        sym(
            "p.I#m(String)",
            "method",
            "public",
            Some("p.I"),
            &["abstract"],
        ),
    ]);
    assert_eq!(reported(&run(&InterfaceMethodAdded, &old, &new)), ["p.I"]);
}

#[test]
fn an_interface_method_removed_and_another_name_added_is_still_reported() {
    let old = snapshot(vec![
        sym("p.I", "interface", "public", None, &[]),
        sym("p.I#m(int)", "method", "public", Some("p.I"), &["abstract"]),
    ]);
    let new = snapshot(vec![
        sym("p.I", "interface", "public", None, &[]),
        sym("p.I#n(int)", "method", "public", Some("p.I"), &["abstract"]),
    ]);
    assert_eq!(reported(&run(&InterfaceMethodAdded, &old, &new)), ["p.I"]);
}
