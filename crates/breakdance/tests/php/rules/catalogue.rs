//! The rule catalogue: ids, messages and silence when nothing changed.

use super::*;
use breakdance::ir::taxonomy::{Code, Facts};

#[test]
fn the_registry_has_each_rule_id_once() {
    let mut ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
}

#[test]
fn every_rule_reports_its_change_once_with_its_message() {
    for (rule, old, new, symbol, message) in scenarios() {
        let found = messages(rule, old, new);
        assert_eq!(
            found,
            vec![(symbol.to_string(), message.to_string())],
            "{rule}"
        );
    }
}

#[test]
fn every_rule_is_silent_when_nothing_changed() {
    for (rule, old, _, _, _) in scenarios() {
        assert!(run(rule, old.clone(), old).is_empty(), "{rule}");
    }
}

/// The change code and the fields each scenario's finding must carry, as `(rule, message, code,
/// (field, value) pairs)`. The message names the scenario, so a rule with several directions has
/// one row for each.
/// A scenario: the rule id, the scenario name, the code and the fields it must report.
type Expected = (
    &'static str,
    &'static str,
    Code,
    &'static [(&'static str, &'static str)],
);

const EXPECTED: &[Expected] = &[
    (
        "TYPE_SUPERTYPE_REMOVED",
        "B no longer has the ancestor A",
        Code::ParentRemoved,
        &[("before", "A")],
    ),
    (
        "CLASS_ABSTRACT_ADDED",
        "class A became abstract",
        Code::ModifierAdded,
        &[("modifier", "abstract")],
    ),
    (
        "CLASS_FINAL_ADDED",
        "class A became final",
        Code::ModifierAdded,
        &[("modifier", "final")],
    ),
    (
        "CLASS_TO_INTERFACE",
        "class A became an interface",
        Code::DeclarationKindChanged,
        &[("before", "class"), ("after", "interface")],
    ),
    (
        "CLASS_TO_TRAIT",
        "class A became a trait",
        Code::DeclarationKindChanged,
        &[("before", "class"), ("after", "trait")],
    ),
    (
        "CLASS_INTERNAL_ADDED",
        "A became @internal",
        Code::AccessReduced,
        &[("before", "public"), ("after", "@internal")],
    ),
    (
        "INTERFACE_TO_CLASS",
        "interface A became a class",
        Code::DeclarationKindChanged,
        &[("before", "interface"), ("after", "class")],
    ),
    (
        "INTERFACE_TO_TRAIT",
        "interface A became a trait",
        Code::DeclarationKindChanged,
        &[("before", "interface"), ("after", "trait")],
    ),
    (
        "TRAIT_TO_CLASS",
        "trait A became a class",
        Code::DeclarationKindChanged,
        &[("before", "trait"), ("after", "class")],
    ),
    (
        "TRAIT_TO_INTERFACE",
        "trait A became an interface",
        Code::DeclarationKindChanged,
        &[("before", "trait"), ("after", "interface")],
    ),
    (
        "CONSTANT_VALUE_CHANGED",
        "constant A::X changed value: 1 -> '1'",
        Code::ValueChanged,
        &[("before", "1"), ("after", "'1'")],
    ),
    (
        "CONSTANT_FINAL_ADDED",
        "constant A::X became final",
        Code::ModifierAdded,
        &[("modifier", "final")],
    ),
    (
        "CONSTANT_VISIBILITY_NARROWED",
        "constant A::X visibility reduced: public -> protected",
        Code::AccessReduced,
        &[("before", "public"), ("after", "protected")],
    ),
    (
        "PROPERTY_INTERNAL_ADDED",
        "A::p became @internal",
        Code::AccessReduced,
        &[("before", "public"), ("after", "@internal")],
    ),
    (
        "PROPERTY_READONLY_ADDED",
        "property A::p became readonly",
        Code::ModifierAdded,
        &[("modifier", "readonly")],
    ),
    (
        "PROPERTY_DEFAULT_CHANGED",
        "property A::p default changed: 1 -> 2",
        Code::DefaultChanged,
        &[("before", "1"), ("after", "2")],
    ),
    (
        "PROPERTY_SCOPE_CHANGED",
        "property A::p changed scope: static -> instance",
        Code::ModifierRemoved,
        &[("modifier", "static")],
    ),
    (
        "PROPERTY_SCOPE_CHANGED",
        "property A::p changed scope: instance -> static",
        Code::ModifierAdded,
        &[("modifier", "static")],
    ),
    (
        "PROPERTY_TYPE_CHANGED",
        "property A::p type changed: int -> string",
        Code::TypeChanged,
        &[("before", "int"), ("after", "string")],
    ),
    (
        "PROPERTY_VISIBILITY_NARROWED",
        "property A::p visibility reduced: protected -> private",
        Code::AccessReduced,
        &[("before", "protected"), ("after", "private")],
    ),
    (
        "METHOD_FINAL_ADDED",
        "method A::m became final",
        Code::ModifierAdded,
        &[("modifier", "final")],
    ),
    (
        "METHOD_SCOPE_CHANGED",
        "method A::m changed scope: instance -> static",
        Code::ModifierAdded,
        &[("modifier", "static")],
    ),
    (
        "METHOD_SCOPE_CHANGED",
        "method A::m changed scope: static -> instance",
        Code::ModifierRemoved,
        &[("modifier", "static")],
    ),
    (
        "METHOD_VISIBILITY_NARROWED",
        "method A::m visibility reduced: public -> private",
        Code::AccessReduced,
        &[("before", "public"), ("after", "private")],
    ),
    (
        "METHOD_PARAMETER_ADDED",
        "optional parameter added to A::m: options",
        Code::ParameterAdded,
        &[("parameter", "options")],
    ),
    (
        "METHOD_ABSTRACT_ADDED",
        "method A::m became abstract",
        Code::ModifierAdded,
        &[("modifier", "abstract")],
    ),
    (
        "PARAMETER_DEFAULT_CHANGED",
        "default value of A::m changed: a: 1 -> 2",
        Code::DefaultChanged,
        &[("parameter", "a"), ("before", "1"), ("after", "2")],
    ),
    (
        "PARAMETER_NAME_CHANGED",
        "parameter of A::m changed name: a -> b",
        Code::ParameterRenamed,
        &[("before", "a"), ("after", "b")],
    ),
    (
        "NO_NAMED_ARGUMENTS_CHANGED",
        "A::m removed from the @no-named-arguments tag",
        Code::ParameterPassingChanged,
        &[("before", "positional"), ("after", "named")],
    ),
    (
        "PARAMETER_REFERENCE_CHANGED",
        "parameter of A::m changed by-reference: x: by-value -> by-reference",
        Code::ParameterPassingChanged,
        &[
            ("parameter", "x"),
            ("before", "by-value"),
            ("after", "by-reference"),
        ],
    ),
    (
        "PARAMETER_KIND_CHANGED",
        "parameter of A::m changed kind: x: positional -> variadic",
        Code::ParameterPassingChanged,
        &[
            ("parameter", "x"),
            ("before", "positional"),
            ("after", "variadic"),
        ],
    ),
    (
        "PARAMETER_TYPE_CHANGED",
        "parameter of A::m changed type: x: int -> string",
        Code::ParameterTypeChanged,
        &[("parameter", "x"), ("before", "int"), ("after", "string")],
    ),
    (
        "RETURN_REFERENCE_CHANGED",
        "return of A::m changed by-reference: by-reference -> by-value",
        Code::ReturnPassingChanged,
        &[("before", "by-reference"), ("after", "by-value")],
    ),
    (
        "RETURN_TYPE_CHANGED",
        "return type of A::m changed: int -> string",
        Code::ReturnTypeChanged,
        &[("before", "int"), ("after", "string")],
    ),
    (
        "PARAMETER_DECLARATION_REMOVED",
        "parameter of A::m removed: x",
        Code::ParameterRemoved,
        &[("parameter", "x")],
    ),
    (
        "PARAMETER_REQUIRED_ADDED",
        "required parameter added to A::m: y",
        Code::ParameterAdded,
        &[("parameter", "y")],
    ),
    (
        "PARAMETER_REQUIRED_CHANGED",
        "parameter of A::m became required: x",
        Code::ParameterMadeRequired,
        &[("parameter", "x")],
    ),
    (
        "INTERFACE_METHOD_ADDED",
        "method A::m was added to an interface",
        Code::MemberRequirementAdded,
        &[("owner", "A")],
    ),
    (
        "FUNCTION_INTERNAL_ADDED",
        "f became @internal",
        Code::AccessReduced,
        &[("before", "public"), ("after", "@internal")],
    ),
    (
        "FUNCTION_REMOVED",
        "function f was removed or marked @internal",
        Code::DeclarationRemoved,
        &[],
    ),
    (
        "PROTECTED_DECLARATION_REMOVED",
        "protected Property A::$p was removed",
        Code::DeclarationRemoved,
        &[],
    ),
];

/// The value of one named field of the facts, or `None` when it is empty.
fn field<'a>(facts: &'a Facts, name: &str) -> Option<&'a str> {
    match name {
        "owner" => facts.owner.as_deref(),
        "parameter" => facts.parameter.as_deref(),
        "modifier" => facts.modifier.as_deref(),
        "before" => facts.before.as_deref(),
        "after" => facts.after.as_deref(),
        other => panic!("no such field {other}"),
    }
}

#[test]
fn every_rule_reports_the_code_and_the_fields_its_change_needs() {
    let scenarios = scenarios();
    assert_eq!(EXPECTED.len(), scenarios.len());
    for (rule, old, new, _, message) in scenarios {
        let row = EXPECTED
            .iter()
            .find(|row| row.0 == rule && row.1 == message)
            .unwrap_or_else(|| panic!("{rule}: no expectation for {message}"));
        let found = run(rule, old, new);
        assert_eq!(found.len(), 1, "{rule}");
        let facts = &found[0].facts;
        assert_eq!(facts.code, row.2, "{rule}");
        for (name, value) in row.3 {
            assert_eq!(field(facts, name), Some(*value), "{rule} {name}");
        }
    }
}

#[test]
fn a_finding_carries_the_snapshot_package_and_the_symbol_namespace() {
    let found_class = run(
        "CLASS_ABSTRACT_ADDED",
        vec![class("App\\Repo")],
        vec![abstract_class("App\\Repo")],
    );
    assert_eq!(found_class[0].facts.package.as_deref(), Some("demo"));
    assert_eq!(found_class[0].facts.namespace.as_deref(), Some("App"));

    let method = run(
        "METHOD_FINAL_ADDED",
        vec![
            class("App\\Repo"),
            member("App\\Repo", "make", Kind::Method, Vis::Public),
        ],
        vec![
            class("App\\Repo"),
            modified(
                member("App\\Repo", "make", Kind::Method, Vis::Public),
                &["final"],
            ),
        ],
    );
    assert_eq!(method[0].facts.namespace.as_deref(), Some("App"));
}
