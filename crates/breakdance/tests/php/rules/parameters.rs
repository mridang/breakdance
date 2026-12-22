//! Parameter lists: a removed trailing optional parameter is not breaking, a removed required
//! or leading one is.

use super::*;
use breakdance::ir::taxonomy::Impact;

#[test]
fn a_removed_trailing_optional_parameter_is_not_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![
            param("one", ParamKind::Positional, Some("int")),
            ModelParam {
                optional: true,
                ..param("options", ParamKind::Positional, Some("array"))
            },
        ],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("one", ParamKind::Positional, Some("int"))],
        None,
    )];
    assert!(run("PARAMETER_DECLARATION_REMOVED", old, new).is_empty());
}

#[test]
fn a_removed_trailing_required_parameter_is_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![
            param("a", ParamKind::Positional, Some("int")),
            param("b", ParamKind::Positional, Some("int")),
        ],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("a", ParamKind::Positional, Some("int"))],
        None,
    )];
    let found = messages("PARAMETER_DECLARATION_REMOVED", old, new);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "A::m");
}

#[test]
fn a_removed_leading_parameter_shifts_the_rest_and_is_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![
            param("one", ParamKind::Positional, None),
            param("two", ParamKind::Positional, None),
        ],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("two", ParamKind::Positional, None)],
        None,
    )];
    let found = messages("PARAMETER_DECLARATION_REMOVED", old, new);
    assert_eq!(
        found,
        vec![(
            "A::m".to_string(),
            "The parameter one of the method A::m was removed. Calls that pass it fail."
                .to_string()
        )]
    );
}

#[test]
fn a_parameter_widened_to_a_union_with_the_old_type_is_not_a_change() {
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
        vec![param("x", ParamKind::Positional, Some("int|string"))],
        None,
    )];
    assert!(run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_parameter_narrowed_to_a_union_without_the_old_type_is_a_change() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int|string"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    assert!(!run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_constructor_widened_on_a_concrete_class_is_not_breaking() {
    let old = vec![callable(
        "A",
        "__construct",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "__construct",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int|string"))],
        None,
    )];
    assert!(run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn an_interface_method_widened_is_breaking_for_its_implementers() {
    let old = vec![
        sym("I", Kind::Interface, Vis::Public),
        callable(
            "I",
            "m",
            Vis::Public,
            vec![param("x", ParamKind::Positional, Some("int"))],
            None,
        ),
    ];
    let new = vec![
        sym("I", Kind::Interface, Vis::Public),
        callable(
            "I",
            "m",
            Vis::Public,
            vec![param("x", ParamKind::Positional, Some("int|string"))],
            None,
        ),
    ];
    let found = messages("PARAMETER_TYPE_CHANGED", old, new);
    assert_eq!(
        found,
        vec![(
            "I::m".to_string(),
            "The parameter x of the method I::m changed from int to int|string. Code written for the old type can fail.".to_string()
        )]
    );
}

/// A parameter with a default value, so a caller may leave it out.
fn defaulted(name: &str) -> ModelParam {
    ModelParam {
        optional: true,
        default: Some("2".into()),
        ..param(name, ParamKind::Positional, None)
    }
}

#[test]
fn a_default_that_a_required_parameter_follows_is_not_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![defaulted("a"), param("b", ParamKind::Positional, None)],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("a", ParamKind::Positional, None), defaulted("b")],
        None,
    )];
    assert!(run("PARAMETER_REQUIRED_CHANGED", old, new).is_empty());
}

/// An optional parameter with the given default value.
fn valued(name: &str, value: &str) -> ModelParam {
    ModelParam {
        default: Some(value.into()),
        ..defaulted(name)
    }
}

#[test]
fn a_changed_default_of_an_optional_parameter_is_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("a", "1")],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("a", "2")],
        None,
    )];
    assert_eq!(
        messages("PARAMETER_DEFAULT_CHANGED", old, new),
        vec![(
            "A::m".to_string(),
            "The default of a in the method A::m changed from 1 to 2. Calls that omit it behave differently.".to_string()
        )]
    );
}

#[test]
fn a_changed_default_that_a_required_parameter_follows_is_not_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("a", "1"), param("b", ParamKind::Positional, None)],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("a", "2"), param("b", ParamKind::Positional, None)],
        None,
    )];
    assert!(run("PARAMETER_DEFAULT_CHANGED", old, new).is_empty());
}

/// A callable marked `@no-named-arguments`, as the HTML's tag list gives it.
fn no_named_arguments(symbol: Symbol) -> Symbol {
    let ext =
        std::iter::once(("no_named_arguments".to_string(), serde_json::json!(true))).collect();
    Symbol { ext, ..symbol }
}

#[test]
fn a_renamed_parameter_at_the_same_position_is_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("a", ParamKind::Positional, None)],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("b", ParamKind::Positional, None)],
        None,
    )];
    assert_eq!(
        messages("PARAMETER_NAME_CHANGED", old, new),
        vec![(
            "A::m".to_string(),
            "A parameter of the method A::m was renamed from a to b. Calls that use the old name fail.".to_string()
        )]
    );
}

#[test]
fn a_renamed_parameter_of_a_callable_without_named_arguments_is_not_breaking() {
    let old = vec![no_named_arguments(callable(
        "A",
        "m",
        Vis::Public,
        vec![param("a", ParamKind::Positional, None)],
        None,
    ))];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("b", ParamKind::Positional, None)],
        None,
    )];
    assert!(run("PARAMETER_NAME_CHANGED", old.clone(), new.clone()).is_empty());
    assert_eq!(
        messages("NO_NAMED_ARGUMENTS_CHANGED", old, new),
        vec![(
            "A::m".to_string(),
            "The parameters of the method A::m are now passed as named, not positional. Calls written for the old form can fail.".to_string()
        )]
    );
}

#[test]
fn a_variadic_parameter_becoming_required_is_added() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![
            param("a", ParamKind::Positional, None),
            param("rest", ParamKind::Variadic, None),
        ],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![
            param("a", ParamKind::Positional, None),
            param("b", ParamKind::Positional, None),
        ],
        None,
    )];
    assert_eq!(
        messages("PARAMETER_REQUIRED_ADDED", old, new),
        vec![(
            "A::m".to_string(),
            "The method A::m has a new parameter b. Calls written for the old signature can fail."
                .to_string()
        )]
    );
}

#[test]
fn an_optional_parameter_added_to_an_overridable_method_is_breaking() {
    let old = vec![callable("A", "m", Vis::Public, vec![], None)];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("options", "[]")],
        None,
    )];
    assert_eq!(
        messages("METHOD_PARAMETER_ADDED", old, new),
        vec![(
            "A::m".to_string(),
            "The method A::m has a new parameter options. Code that implements or overrides it fails.".to_string()
        )]
    );
}

#[test]
fn an_optional_parameter_added_to_an_overridable_method_breaks_its_implementers() {
    let old = vec![callable("A", "m", Vis::Public, vec![], None)];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("options", "[]")],
        None,
    )];
    let found = run("METHOD_PARAMETER_ADDED", old, new);
    assert_eq!(found[0].facts.impact, Impact::Implementers);
}

#[test]
fn an_optional_parameter_added_to_a_private_method_is_not_breaking() {
    let old = vec![callable("A", "m", Vis::Private, vec![], None)];
    let new = vec![callable(
        "A",
        "m",
        Vis::Private,
        vec![valued("options", "[]")],
        None,
    )];
    assert!(run("METHOD_PARAMETER_ADDED", old, new).is_empty());
}

fn constructor(owner: &str, vis: Vis, params: Vec<ModelParam>) -> Symbol {
    let mut s = callable(owner, "__construct", vis, params, None);
    s.kind = Kind::Constructor;
    s
}

#[test]
fn an_optional_parameter_added_to_a_constructor_is_not_breaking() {
    let old = vec![constructor("A", Vis::Public, vec![])];
    let new = vec![constructor("A", Vis::Public, vec![valued("extra", "0")])];
    assert!(run("METHOD_PARAMETER_ADDED", old, new).is_empty());
}

#[test]
fn an_optional_parameter_added_to_an_abstract_constructor_is_breaking() {
    let abstract_ctor = |params| modified(constructor("A", Vis::Public, params), &["abstract"]);
    let old = vec![abstract_ctor(vec![])];
    let new = vec![abstract_ctor(vec![valued("extra", "0")])];
    assert_eq!(run("METHOD_PARAMETER_ADDED", old, new).len(), 1);
}

#[test]
fn a_required_parameter_added_to_a_constructor_is_still_breaking() {
    let old = vec![constructor("A", Vis::Public, vec![])];
    let new = vec![constructor(
        "A",
        Vis::Public,
        vec![param("extra", ParamKind::Positional, Some("int"))],
    )];
    assert_eq!(run("PARAMETER_REQUIRED_ADDED", old, new).len(), 1);
}
