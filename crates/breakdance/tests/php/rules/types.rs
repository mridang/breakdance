//! Parameter and return types: widening and narrowing are not breaking.

use super::*;

#[test]
fn a_parameter_gaining_null_is_a_widening_not_a_change() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int|null"))],
        None,
    )];
    assert!(run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_parameter_widened_to_mixed_is_not_a_change() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("mixed"))],
        None,
    )];
    assert!(run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_return_type_losing_null_is_a_narrowing_not_a_change() {
    let old = vec![callable("A", "m", Vis::Public, vec![], Some("int|null"))];
    let new = vec![callable("A", "m", Vis::Public, vec![], Some("int"))];
    assert!(run("RETURN_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn dropping_a_return_type_is_breaking() {
    let old = vec![callable("A", "m", Vis::Public, vec![], Some("int"))];
    let new = vec![callable("A", "m", Vis::Public, vec![], None)];
    let found = messages("RETURN_TYPE_CHANGED", old, new);
    assert_eq!(
        found,
        vec![(
            "A::m".to_string(),
            "The method A::m no longer returns int. Code that uses the result fails.".to_string()
        )]
    );
}

#[test]
fn a_return_type_changed_only_in_case_is_not_a_change() {
    let old = vec![callable("A", "m", Vis::Public, vec![], Some("Thing"))];
    let new = vec![callable("A", "m", Vis::Public, vec![], Some("thing"))];
    assert!(run("RETURN_TYPE_CHANGED", old, new).is_empty());
}

fn method_taking(vis: Vis, old: &str, new: &str) -> (Vec<Symbol>, Vec<Symbol>) {
    let build = |ty| {
        vec![callable(
            "A",
            "m",
            vis,
            vec![param("x", ParamKind::Positional, Some(ty))],
            None,
        )]
    };
    (build(old), build(new))
}

#[test]
fn a_widened_parameter_of_an_overridable_method_is_for_review() {
    for new in ["int|string", "?int", "mixed"] {
        let (old, new) = method_taking(Vis::Public, "int", new);
        let found = run("METHOD_PARAMETER_TYPE_WIDENED", old, new);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, breakdance::ir::rule::Severity::Review);
    }
}

#[test]
fn a_parameter_that_loses_its_type_on_an_overridable_method_is_for_review() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Protected,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Protected,
        vec![param("x", ParamKind::Positional, None)],
        None,
    )];
    assert_eq!(run("METHOD_PARAMETER_TYPE_WIDENED", old, new).len(), 1);
}

#[test]
fn a_narrowed_parameter_is_not_reported_as_widened() {
    let (old, new) = method_taking(Vis::Public, "int|string", "int");
    assert!(run("METHOD_PARAMETER_TYPE_WIDENED", old, new).is_empty());
}

#[test]
fn a_widened_parameter_of_a_private_method_is_not_reported() {
    let (old, new) = method_taking(Vis::Private, "int", "int|string");
    assert!(run("METHOD_PARAMETER_TYPE_WIDENED", old, new).is_empty());
}

#[test]
fn a_widened_parameter_of_a_constructor_is_not_reported() {
    let ctor = |ty: &str| {
        let mut s = callable(
            "A",
            "__construct",
            Vis::Public,
            vec![param("x", ParamKind::Positional, Some(ty))],
            None,
        );
        s.kind = Kind::Constructor;
        s
    };
    assert!(
        run(
            "METHOD_PARAMETER_TYPE_WIDENED",
            vec![ctor("int")],
            vec![ctor("int|string")]
        )
        .is_empty()
    );
}

#[test]
fn a_widened_parameter_of_a_final_method_is_not_reported() {
    let build = |ty: &str| {
        modified(
            callable(
                "A",
                "m",
                Vis::Public,
                vec![param("x", ParamKind::Positional, Some(ty))],
                None,
            ),
            &["final"],
        )
    };
    assert!(
        run(
            "METHOD_PARAMETER_TYPE_WIDENED",
            vec![build("int")],
            vec![build("int|string")]
        )
        .is_empty()
    );
}

#[test]
fn a_narrowed_parameter_of_an_overridable_method_is_still_breaking() {
    let (old, new) = method_taking(Vis::Public, "int|string", "int");
    let found = run("PARAMETER_TYPE_CHANGED", old, new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, breakdance::ir::rule::Severity::Breaking);
}

fn function_returning(ty: &str) -> Vec<Symbol> {
    let mut s = callable("", "f", Vis::Public, vec![], Some(ty));
    s.kind = Kind::Function;
    s.parent = None;
    vec![s]
}

#[test]
fn a_function_return_narrowed_from_a_union_to_one_member_is_not_a_change() {
    let old = function_returning("int|string");
    let new = function_returning("int");
    assert!(run("RETURN_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_function_return_widened_or_changed_is_breaking() {
    for (old, new) in [
        ("int", "int|string"),
        ("int|string", "bool"),
        ("int", "string"),
    ] {
        let found = run(
            "RETURN_TYPE_CHANGED",
            function_returning(old),
            function_returning(new),
        );
        assert_eq!(found.len(), 1, "{old} -> {new}");
    }
}

#[test]
fn a_method_return_narrowed_from_a_union_is_still_breaking() {
    let old = vec![callable("A", "m", Vis::Public, vec![], Some("int|string"))];
    let new = vec![callable("A", "m", Vis::Public, vec![], Some("int"))];
    assert_eq!(run("RETURN_TYPE_CHANGED", old, new).len(), 1);
}
