//! Abstract methods added to a public interface or abstract class.

use super::builders::*;
use super::support::*;
use breakdance::ir::rule::Severity;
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
