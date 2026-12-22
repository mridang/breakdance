//! Type parameters that are renamed, loosened, tightened or reordered.

use super::builders::*;
use super::support::*;
use breakdance::model::Snapshot;

const NUM: &[&str] = &["java.lang.Number"];

fn generic(params: &[(&str, &[&str])]) -> Snapshot {
    snapshot(vec![with_generics(
        sym("p.B", "class", "public", None, &[]),
        params,
    )])
}

fn rows(old: &Snapshot, new: &Snapshot) -> Vec<String> {
    run_all(old, new).into_iter().map(|(_, s)| s).collect()
}

#[test]
fn a_renamed_type_parameter_is_not_reported() {
    assert!(rows(&generic(&[("T", &[])]), &generic(&[("E", &[])])).is_empty());
}

#[test]
fn a_renamed_type_parameter_keeps_its_members_unreported() {
    let boxed = |name: &str| {
        let c = with_generics(sym("p.B", "class", "public", None, &[]), &[(name, &[])]);
        let m = with_signature(
            sym(
                "p.B#put(java.lang.Object)",
                "method",
                "public",
                Some("p.B"),
                &[],
            ),
            &[name],
            Some(name),
            &[],
        );
        snapshot(vec![c, m])
    };
    assert!(rows(&boxed("T"), &boxed("E")).is_empty());
}

/// A class with one generic method `m`, whose type parameter is `name` with the given bounds,
/// whose parameter has the type `param`, and which returns `result`, keyed by the signature the
/// page shows.
fn method_of(name: &str, bounds: &[&str], param: &str, result: &str, vis: &str) -> Snapshot {
    let class = sym("p.B", "class", "public", None, &[]);
    let method = with_generics(
        with_signature(
            sym(&format!("p.B#m({param})"), "method", vis, Some("p.B"), &[]),
            &[param],
            Some(result),
            &[],
        ),
        &[(name, bounds)],
    );
    snapshot(vec![class, method])
}

fn generic_method(name: &str, param: &str) -> Snapshot {
    method_of(name, &[], param, "void", "public")
}

#[test]
fn a_renamed_method_type_parameter_is_not_reported() {
    assert!(rows(&generic_method("T", "T"), &generic_method("E", "E")).is_empty());
}

/// A rename that comes with another change is still reported, since only the removed row can say
/// that the old signature is gone.
#[test]
fn a_renamed_method_type_parameter_with_another_change_is_still_removed() {
    let old = generic_method("T", "T");
    let number = ["java.lang.Number"];
    for new in [
        method_of("E", &number, "E", "void", "public"),
        method_of("E", &[], "E", "java.lang.String", "public"),
        method_of("E", &[], "E", "void", "protected"),
    ] {
        assert_eq!(rows(&old, &new), ["p.B#m(T)"]);
    }
}

#[test]
fn a_method_whose_generic_parameter_became_a_concrete_type_is_still_removed() {
    assert_eq!(
        rows(
            &generic_method("T", "T"),
            &generic_method("T", "java.lang.String")
        ),
        ["p.B#m(T)"]
    );
}

#[test]
fn a_method_whose_generic_parameter_became_another_position_is_still_removed() {
    let two = |a: &str, b: &str, first: &str, second: &str| {
        let method = with_generics(
            with_signature(
                sym(
                    &format!("p.B#m({first}, {second})"),
                    "method",
                    "public",
                    Some("p.B"),
                    &[],
                ),
                &[first, second],
                Some("void"),
                &[],
            ),
            &[(a, &[]), (b, &[])],
        );
        snapshot(vec![sym("p.B", "class", "public", None, &[]), method])
    };
    assert_eq!(
        rows(
            &two("T", "U", "T", "java.lang.String"),
            &two("T", "U", "java.lang.String", "T")
        ),
        ["p.B#m(T, java.lang.String)"]
    );
}

#[test]
fn a_removed_bound_is_not_reported() {
    assert!(rows(&generic(&[("T", NUM)]), &generic(&[("T", &[])])).is_empty());
}

#[test]
fn a_tightened_bound_is_reported() {
    assert_eq!(
        rows(&generic(&[("T", &[])]), &generic(&[("T", NUM)])),
        ["p.B"]
    );
}

#[test]
fn a_changed_bound_is_reported() {
    let other: &[&str] = &["java.lang.CharSequence"];
    assert_eq!(
        rows(&generic(&[("T", NUM)]), &generic(&[("T", other)])),
        ["p.B"]
    );
}

#[test]
fn removing_every_type_parameter_is_reported() {
    assert_eq!(rows(&generic(&[("T", &[])]), &generic(&[])), ["p.B"]);
}

#[test]
fn swapped_bounds_are_reported() {
    let other: &[&str] = &["java.lang.CharSequence"];
    let old = generic(&[("A", NUM), ("B", other)]);
    let new = generic(&[("A", other), ("B", NUM)]);
    assert_eq!(rows(&old, &new), ["p.B"]);
}

#[test]
fn a_bound_loosened_to_a_super_wildcard_is_not_reported() {
    let comparable = |bound: &'static str| method_of("T", &[bound], "T", "void", "public");
    let old = comparable("java.lang.Comparable<T>");
    let new = comparable("java.lang.Comparable<? super T>");
    assert!(rows(&old, &new).is_empty());
    assert_eq!(rows(&new, &old), ["p.B#m(T)"]);
}

fn taking(param: &str) -> Snapshot {
    let method = with_signature(
        sym(
            "p.B#take(java.util.List)",
            "method",
            "public",
            Some("p.B"),
            &[],
        ),
        &[param],
        Some("void"),
        &[],
    );
    snapshot(vec![sym("p.B", "class", "public", None, &[]), method])
}

#[test]
fn a_parameter_widened_to_an_extends_wildcard_is_not_reported() {
    let narrow = taking("java.util.List<java.lang.String>");
    let wide = taking("java.util.List<? extends java.lang.CharSequence>");
    assert!(rows(&narrow, &wide).is_empty());
    assert_eq!(rows(&wide, &narrow), ["p.B#take(java.util.List)"]);
}

/// The javadoc page of `demo.Safe` with one generic method whose type parameter is `tp`.
fn javadoc_page(tp: &str, returns: &str) -> String {
    crate::html_pages::page(
        "demo",
        "Class Safe",
        &format!(
            r#"<section class="class-description" id="class-description"><div class="type-signature"><span class="modifiers">public class </span><span class="element-name type-name-label">Safe</span></div></section>
<section class="details"><ul class="details-list"><li><section class="method-details" id="method-detail"><ul class="member-list"><li>
<section class="detail" id="renameTp({tp})"><h3>renameTp</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="modifiers">public</span>&nbsp;<span class="type-parameters">&lt;{tp}&gt;</span>&nbsp;<span class="return-type">{returns}</span>&nbsp;<span class="element-name">renameTp</span><wbr><span class="parameters">({tp}&nbsp;a)</span></div>
</div></section></li></ul></section></li></ul></section>"#
        ),
    )
}

/// The page of a generic method is read with its type parameters, so a renamed one is not a
/// removal, and a rename with a changed result still is.
#[test]
fn a_renamed_method_type_parameter_on_a_javadoc_page_is_not_reported() {
    use breakdance::languages::java::parser::adapt_html;
    let read = |tp: &str, returns: &str| adapt_html(&[javadoc_page(tp, returns).as_str()]).unwrap();
    let old = read("T", "void");
    let method = old.symbols.iter().find(|s| s.name == "renameTp").unwrap();
    assert_eq!(method.type_params[0].name, "T");
    assert!(run_all(&old, &read("E", "void")).is_empty());
    let changed = run_all(&old, &read("E", "int"));
    assert!(
        changed
            .iter()
            .any(|(_, symbol)| symbol.contains("renameTp")),
        "{changed:?}"
    );
}

/// A class `p.S` that extends `p.Base<arg>`, declaring the type parameters `params`.
fn subclass(arg: &str, params: &[&str]) -> Snapshot {
    let declared: Vec<(&str, &[&str])> = params.iter().map(|p| (*p, &[][..])).collect();
    let mut sub = with_generics(sym("p.S", "class", "public", None, &[]), &declared);
    sub["supertypes"] = serde_json::json!([{
        "relation": "extends",
        "ty": {
            "text": format!("p.Base<{arg}>"),
            "origin": "internal",
            "target": "p.Base",
            "args": [],
            "nullable": null
        }
    }]);
    let base = with_generics(sym("p.Base", "class", "public", None, &[]), &[("T", &[])]);
    snapshot(vec![sub, base])
}

#[test]
fn a_changed_type_argument_of_the_superclass_is_reported() {
    let old = subclass("java.lang.String", &[]);
    let new = subclass("java.lang.Integer", &[]);
    assert!(
        run_all(&old, &new)
            .iter()
            .any(|(_, symbol)| symbol == "p.S")
    );
}

#[test]
fn an_unchanged_type_argument_of_the_superclass_is_not_reported() {
    let same = || subclass("java.lang.String", &[]);
    assert!(rows(&same(), &same()).is_empty());
}

#[test]
fn a_renamed_type_parameter_passed_to_the_superclass_is_not_reported() {
    assert!(rows(&subclass("T", &["T"]), &subclass("E", &["E"])).is_empty());
}

#[test]
fn a_type_parameter_passed_on_to_the_superclass_that_changes_position_is_reported() {
    let old = subclass("T", &["T", "U"]);
    let new = subclass("U", &["T", "U"]);
    assert!(rows(&old, &new).iter().any(|symbol| symbol == "p.S"));
}
