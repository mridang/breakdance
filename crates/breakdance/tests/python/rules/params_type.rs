//! The PARAMETER_TYPE_CHANGED rule: annotations that change, and annotations that only widen.

use super::parameter_fixtures::{f, two_positional};
use super::testing::{base, class, member, package, param, run, run_all, without};
use breakdance::languages::python::rules::{
    parameter_declaration_removed::*, parameter_type_changed::*,
};
use breakdance::model::Kind;
use breakdance::model::ParamKind as Model;

fn annotated(name: &str, ty: &str) -> breakdance::model::Param {
    let mut p = param(name, Model::Positional, false, None);
    p.ty = Some(breakdance::model::TypeRef::text(ty));
    p
}

#[test]
fn a_changed_annotation_is_one_finding_with_both_texts() {
    let old = package(vec![f(vec![annotated("a", "int")])]);
    let new = package(vec![f(vec![annotated("a", "str")])]);
    let findings = run(&ParameterTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The parameter a of the function f changed from int to str. Code written for the old type can fail."
    );
}

#[test]
fn widening_an_annotation_to_optional_gives_no_finding() {
    let old = package(vec![f(vec![annotated("a", "int")])]);
    let new = package(vec![f(vec![annotated("a", "int | None")])]);
    assert!(run(&ParameterTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_parameter_without_an_annotation_on_one_side_gives_no_finding() {
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![
        annotated("a", "int"),
        param("b", Model::Positional, false, None),
    ])]);
    assert!(run(&ParameterTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_function_missing_from_the_new_snapshot_is_not_a_pair() {
    let old = package(vec![two_positional()]);
    let new = without(&old, "pkg.f");
    assert!(run(&ParameterDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn a_changed_parameter_type_names_the_parameter_and_both_types() {
    use breakdance::ir::taxonomy::Code;
    let old = package(vec![f(vec![annotated("a", "int")])]);
    let new = package(vec![f(vec![annotated("a", "str")])]);
    let findings = run(&ParameterTypeChanged, &old, &new);
    assert_eq!(findings[0].facts.code, Code::ParameterTypeChanged);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("a"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("int"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("str"));
}

#[test]
fn widening_an_annotation_to_any_gives_no_finding() {
    let old = package(vec![f(vec![annotated("a", "int")])]);
    let new = package(vec![f(vec![annotated("a", "Any")])]);
    assert!(run(&ParameterTypeChanged, &old, &new).is_empty());
    assert!(run_all(&old, &new).is_empty());
}

#[test]
fn narrowing_an_annotation_from_any_is_one_finding() {
    let old = package(vec![f(vec![annotated("a", "Any")])]);
    let new = package(vec![f(vec![annotated("a", "int")])]);
    assert_eq!(run(&ParameterTypeChanged, &old, &new).len(), 1);
}

#[test]
fn widening_an_annotation_to_a_builtin_superclass_gives_no_finding() {
    for (old, new) in [
        ("bool", "int"),
        ("int", "float"),
        ("ValueError", "Exception"),
    ] {
        let before = package(vec![f(vec![annotated("a", old)])]);
        let after = package(vec![f(vec![annotated("a", new)])]);
        assert!(
            run(&ParameterTypeChanged, &before, &after).is_empty(),
            "{old}"
        );
        assert!(run_all(&before, &after).is_empty(), "{old} -> {new}");
    }
}

#[test]
fn widening_an_annotation_to_a_documented_superclass_gives_no_finding() {
    let family = |ty: &str| {
        let mut child = class("pkg.Child", "pkg");
        child.supertypes.push(base("Parent"));
        package(vec![
            class("pkg.Parent", "pkg"),
            child,
            f(vec![annotated("a", ty)]),
        ])
    };
    assert!(run(&ParameterTypeChanged, &family("Child"), &family("Parent")).is_empty());
    assert!(run_all(&family("Child"), &family("Parent")).is_empty());
}

#[test]
fn narrowing_an_annotation_to_a_subclass_is_still_one_finding() {
    for (old, new) in [
        ("int", "bool"),
        ("float", "int"),
        ("Exception", "ValueError"),
    ] {
        let before = package(vec![f(vec![annotated("a", old)])]);
        let after = package(vec![f(vec![annotated("a", new)])]);
        assert_eq!(
            run(&ParameterTypeChanged, &before, &after).len(),
            1,
            "{old}"
        );
    }
}

#[test]
fn widening_a_list_to_a_sequence_gives_no_finding() {
    let old = package(vec![f(vec![annotated("a", "List[int]")])]);
    let new = package(vec![f(vec![annotated("a", "Sequence[int]")])]);
    assert!(run(&ParameterTypeChanged, &old, &new).is_empty());
    assert!(run_all(&old, &new).is_empty());
}

#[test]
fn narrowing_a_sequence_to_a_list_is_one_finding() {
    let old = package(vec![f(vec![annotated("a", "Sequence[int]")])]);
    let new = package(vec![f(vec![annotated("a", "List[int]")])]);
    assert_eq!(run(&ParameterTypeChanged, &old, &new).len(), 1);
}

#[test]
fn changing_the_element_type_of_a_widened_collection_is_one_finding() {
    let old = package(vec![f(vec![annotated("a", "List[int]")])]);
    let new = package(vec![f(vec![annotated("a", "Sequence[str]")])]);
    assert_eq!(run(&ParameterTypeChanged, &old, &new).len(), 1);
}

fn through_alias(ty: &str, alias: &str) -> breakdance::model::Snapshot {
    let mut name = member("pkg.IntAlias", Kind::Variable, "pkg");
    name.value = Some(alias.into());
    package(vec![f(vec![annotated("a", ty)]), name])
}

#[test]
fn an_annotation_that_becomes_an_alias_of_the_old_type_gives_no_finding() {
    let old = through_alias("int", "int");
    let new = through_alias("IntAlias", "int");
    assert!(run(&ParameterTypeChanged, &old, &new).is_empty());
    assert!(run_all(&old, &new).is_empty());
}

#[test]
fn an_annotation_that_becomes_an_alias_of_another_type_is_a_finding() {
    let old = through_alias("int", "str");
    let new = through_alias("IntAlias", "str");
    assert_eq!(run(&ParameterTypeChanged, &old, &new).len(), 1);
}

fn respelled(old: &str, new: &str) -> usize {
    let before = package(vec![f(vec![annotated("a", old)])]);
    let after = package(vec![f(vec![annotated("a", new)])]);
    run(&ParameterTypeChanged, &before, &after).len()
}

#[test]
fn respelling_a_collection_gives_no_finding() {
    assert_eq!(respelled("List[int]", "list[int]"), 0);
    assert_eq!(respelled("Dict[str, int]", "dict[str, int]"), 0);
}

#[test]
fn respelling_an_optional_gives_no_finding() {
    assert_eq!(respelled("Optional[int]", "int | None"), 0);
}

#[test]
fn a_respelled_collection_with_another_element_type_is_one_finding() {
    assert_eq!(respelled("List[int]", "list[str]"), 1);
}

#[test]
fn an_optional_that_becomes_required_or_changes_type_is_one_finding() {
    assert_eq!(respelled("Optional[int]", "int"), 1);
    assert_eq!(respelled("Optional[int]", "Optional[str]"), 1);
}
