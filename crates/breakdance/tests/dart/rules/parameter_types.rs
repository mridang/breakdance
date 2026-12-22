//! Parameter type rules: narrowing and widening, dynamic, record shapes and default values.

use super::*;
use breakdance::ir::rule::Severity;
use breakdance::model::Snapshot;

#[test]
fn narrowing_a_parameter_is_changed_type_and_widening_is_not() {
    let wide = |t: &str| snapshot(vec![class("C"), method("C", "m", &[("a", t, false)], None)]);
    let findings = run("PARAMETER_TYPE_CHANGED", &wide("String?"), &wide("String"));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ParameterTypeChanged);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("a"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("String?"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("String"));
    assert!(run("PARAMETER_TYPE_CHANGED", &wide("String"), &wide("String?")).is_empty());
}

#[test]
fn a_parameter_with_dynamic_is_not_graded() {
    let with = |t: &str| snapshot(vec![class("C"), method("C", "m", &[("a", t, false)], None)]);
    assert!(run("PARAMETER_TYPE_CHANGED", &with("dynamic"), &with("String")).is_empty());
}

#[test]
fn a_record_parameter_that_changes_is_changed_type() {
    let with = |t: &str| snapshot(vec![class("C"), method("C", "m", &[("a", t, false)], None)]);
    assert_eq!(
        run(
            "PARAMETER_TYPE_CHANGED",
            &with("(int a)"),
            &with("(int a, int b)")
        )
        .len(),
        1
    );
}

#[test]
fn a_parameter_default_that_changes_is_changed_default() {
    let with_default = |d: &str| {
        let mut m = method("C", "m", &[("a", "int", true)], None);
        m.signature.as_mut().unwrap().params[0].default = Some(d.into());
        snapshot(vec![class("C"), m])
    };
    let findings = run(
        "PARAMETER_DEFAULT_CHANGED",
        &with_default("1"),
        &with_default("2"),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::DefaultChanged);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("a"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("1"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("2"));
    assert!(
        run(
            "PARAMETER_DEFAULT_CHANGED",
            &with_default("1"),
            &with_default("1")
        )
        .is_empty()
    );
}

/// The class `Api` whose method `takes` has the parameter written as `parameter`.
fn takes(parameter: &str) -> Snapshot {
    let body = format!(
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="takes" class="callable"><span class="name"><a
href="../demo_lib/Api/takes.html">takes</a></span><span class="signature">({parameter})
<span class="returntype parameter">&#8594; void</span></span></dt><dd>Takes.</dd></dl></section>"#
    );
    crate::common::snap(&[
        crate::common::library(""),
        crate::common::page(crate::common::API_DESC, &body),
    ])
}

/// A parameter `cb` of the type `int`, as dartdoc writes it.
const PLAIN: &str = r#"<span class="parameter" id="takes-param-cb"><span
class="type-annotation">int</span> <span class="parameter-name">cb</span></span>"#;

/// A parameter `cb` of the type `int Function()`, as dartdoc writes it: the return type before
/// the name and the empty list after it.
const FUNCTION: &str = r#"<span class="parameter" id="takes-param-cb"><span
class="type-annotation">int</span> <span class="parameter-name">cb</span>()</span>"#;

/// A parameter `cb` of the type `int Function(String)`.
const FUNCTION_OF_STRING: &str = r#"<span class="parameter" id="takes-param-cb"><span
class="type-annotation">int</span> <span class="parameter-name">cb</span>(<span
class="parameter" id="param-s"><span class="type-annotation">String</span> <span
class="parameter-name">s</span></span>)</span>"#;

#[test]
fn a_parameter_that_becomes_a_function_type_is_reported_with_both_types() {
    let findings = checked(&takes(PLAIN), &takes(FUNCTION));
    let found = about(&findings, "package:demo_lib/demo_lib.dart#Api.takes");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Breaking);
    assert_eq!(found[0].facts.code, Code::ParameterTypeChanged);
    assert_eq!(found[0].facts.parameter.as_deref(), Some("cb"));
    assert_eq!(found[0].facts.before.as_deref(), Some("int"));
    assert_eq!(found[0].facts.after.as_deref(), Some("int Function()"));
}

#[test]
fn a_function_type_parameter_that_becomes_a_plain_type_is_reported() {
    let findings = checked(&takes(FUNCTION), &takes(PLAIN));
    let found = about(&findings, "package:demo_lib/demo_lib.dart#Api.takes");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.before.as_deref(), Some("int Function()"));
}

#[test]
fn a_function_type_parameter_whose_own_parameters_change_is_reported() {
    let findings = checked(&takes(FUNCTION), &takes(FUNCTION_OF_STRING));
    let found = about(&findings, "package:demo_lib/demo_lib.dart#Api.takes");
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].facts.after.as_deref(),
        Some("int Function(String s)")
    );
}

#[test]
fn a_function_type_parameter_that_does_not_change_is_not_reported() {
    let findings = checked(&takes(FUNCTION), &takes(FUNCTION));
    assert!(about(&findings, "package:demo_lib/demo_lib.dart#Api.takes").is_empty());
}

fn through_typedef(typedef: &str, ty: &str) -> Snapshot {
    let mut alias = public(Symbol::new(
        "pkg.Callback",
        breakdance::model::Kind::TypeAlias,
        "Callback",
    ));
    alias.ty = Some(breakdance::model::TypeRef::text(typedef));
    snapshot(vec![
        alias,
        class("C"),
        method("C", "run", &[("f", ty, false)], None),
    ])
}

#[test]
fn a_parameter_spelled_through_a_typedef_of_its_old_type_is_not_changed() {
    let old = through_typedef("void Function(int a)", "void Function(int a)");
    let new = through_typedef("void Function(int a)", "Callback");
    assert!(checked(&old, &new).is_empty());
}

#[test]
fn a_parameter_spelled_out_after_a_typedef_of_its_type_is_not_changed() {
    let old = through_typedef("void Function(int a)", "Callback");
    let new = through_typedef("void Function(int a)", "void Function(int a)");
    assert!(checked(&old, &new).is_empty());
}

#[test]
fn a_parameter_spelled_through_a_typedef_of_another_type_is_changed() {
    let old = through_typedef("void Function(int a)", "void Function(int a)");
    let new = through_typedef("void Function(String a)", "Callback");
    assert!(!about(&checked(&old, &new), "pkg.C.run").is_empty());
}
