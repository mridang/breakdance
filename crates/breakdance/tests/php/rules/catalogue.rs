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
        "The class B no longer extends or implements A. Code that uses it that way fails.",
        Code::ParentRemoved,
        &[("before", "A")],
    ),
    (
        "CLASS_ABSTRACT_ADDED",
        "The class A is now abstract. Code that creates or calls it directly fails, and subclasses must implement it.",
        Code::ModifierAdded,
        &[("modifier", "abstract")],
    ),
    (
        "CLASS_FINAL_ADDED",
        "The class A is now final. Code that extends or overrides it fails.",
        Code::ModifierAdded,
        &[("modifier", "final")],
    ),
    (
        "CLASS_TO_INTERFACE",
        "A changed kind from class to interface. Code that relies on the old kind fails.",
        Code::DeclarationKindChanged,
        &[("before", "class"), ("after", "interface")],
    ),
    (
        "CLASS_TO_TRAIT",
        "A changed kind from class to trait. Code that relies on the old kind fails.",
        Code::DeclarationKindChanged,
        &[("before", "class"), ("after", "trait")],
    ),
    (
        "CLASS_INTERNAL_ADDED",
        "The class A changed from public to @internal. Some outside code can no longer use it as before.",
        Code::AccessReduced,
        &[("before", "public"), ("after", "@internal")],
    ),
    (
        "INTERFACE_TO_CLASS",
        "A changed kind from interface to class. Code that relies on the old kind fails.",
        Code::DeclarationKindChanged,
        &[("before", "interface"), ("after", "class")],
    ),
    (
        "INTERFACE_TO_TRAIT",
        "A changed kind from interface to trait. Code that relies on the old kind fails.",
        Code::DeclarationKindChanged,
        &[("before", "interface"), ("after", "trait")],
    ),
    (
        "TRAIT_TO_CLASS",
        "A changed kind from trait to class. Code that relies on the old kind fails.",
        Code::DeclarationKindChanged,
        &[("before", "trait"), ("after", "class")],
    ),
    (
        "TRAIT_TO_INTERFACE",
        "A changed kind from trait to interface. Code that relies on the old kind fails.",
        Code::DeclarationKindChanged,
        &[("before", "trait"), ("after", "interface")],
    ),
    (
        "CONSTANT_VALUE_CHANGED",
        "The value of the constant A::X changed from 1 to '1'. Programs behave differently.",
        Code::ValueChanged,
        &[("before", "1"), ("after", "'1'")],
    ),
    (
        "CONSTANT_FINAL_ADDED",
        "The constant A::X is now final. Code that writes to it fails.",
        Code::ModifierAdded,
        &[("modifier", "final")],
    ),
    (
        "CONSTANT_VISIBILITY_NARROWED",
        "The constant A::X changed from public to protected. Some outside code can no longer use it as before.",
        Code::AccessReduced,
        &[("before", "public"), ("after", "protected")],
    ),
    (
        "PROPERTY_INTERNAL_ADDED",
        "The property A::p changed from public to @internal. Some outside code can no longer use it as before.",
        Code::AccessReduced,
        &[("before", "public"), ("after", "@internal")],
    ),
    (
        "PROPERTY_READONLY_ADDED",
        "The property A::p is now read-only. Code that writes to it fails.",
        Code::ModifierAdded,
        &[("modifier", "read-only")],
    ),
    (
        "PROPERTY_DEFAULT_CHANGED",
        "The default of the property A::p changed from 1 to 2. Code that relies on it behaves differently.",
        Code::DefaultChanged,
        &[("before", "1"), ("after", "2")],
    ),
    (
        "PROPERTY_SCOPE_CHANGED",
        "The property A::p is no longer static. Code that depends on it being static fails.",
        Code::ModifierRemoved,
        &[("modifier", "static")],
    ),
    (
        "PROPERTY_SCOPE_CHANGED",
        "The property A::p is now static. Code that uses it through an instance can fail.",
        Code::ModifierAdded,
        &[("modifier", "static")],
    ),
    (
        "PROPERTY_TYPE_CHANGED",
        "The type of the property A::p changed from int to string. Code that expects int fails.",
        Code::TypeChanged,
        &[("before", "int"), ("after", "string")],
    ),
    (
        "ENUM_BACKING_TYPE_CHANGED",
        "The type of the enum A changed from string to int. Code that expects string fails.",
        Code::TypeChanged,
        &[("before", "string"), ("after", "int")],
    ),
    (
        "PROPERTY_VISIBILITY_NARROWED",
        "The property A::p changed from protected to private. Some outside code can no longer use it as before.",
        Code::AccessReduced,
        &[("before", "protected"), ("after", "private")],
    ),
    (
        "METHOD_FINAL_ADDED",
        "The method A::m is now final. Code that extends or overrides it fails.",
        Code::ModifierAdded,
        &[("modifier", "final")],
    ),
    (
        "METHOD_SCOPE_CHANGED",
        "The method A::m is now static. Code that uses it through an instance can fail.",
        Code::ModifierAdded,
        &[("modifier", "static")],
    ),
    (
        "METHOD_SCOPE_CHANGED",
        "The method A::m is no longer static. Code that depends on it being static fails.",
        Code::ModifierRemoved,
        &[("modifier", "static")],
    ),
    (
        "METHOD_VISIBILITY_NARROWED",
        "The method A::m changed from public to private. Some outside code can no longer use it as before.",
        Code::AccessReduced,
        &[("before", "public"), ("after", "private")],
    ),
    (
        "METHOD_PARAMETER_ADDED",
        "The method A::m has a new parameter options. Code that implements or overrides it fails.",
        Code::ParameterAdded,
        &[("parameter", "options")],
    ),
    (
        "METHOD_PARAMETER_TYPE_WIDENED",
        "The parameter x of the method A::m changed from int to int|string. Code written for the old type can fail.",
        Code::ParameterTypeChanged,
        &[
            ("parameter", "x"),
            ("before", "int"),
            ("after", "int|string"),
        ],
    ),
    (
        "METHOD_ABSTRACT_ADDED",
        "The method A::m is now abstract. Code that creates or calls it directly fails, and subclasses must implement it.",
        Code::ModifierAdded,
        &[("modifier", "abstract")],
    ),
    (
        "PARAMETER_DEFAULT_CHANGED",
        "The default of a in the method A::m changed from 1 to 2. Calls that omit it behave differently.",
        Code::DefaultChanged,
        &[("parameter", "a"), ("before", "1"), ("after", "2")],
    ),
    (
        "PARAMETER_NAME_CHANGED",
        "A parameter of the method A::m was renamed from a to b. Calls that use the old name fail.",
        Code::ParameterRenamed,
        &[("before", "a"), ("after", "b")],
    ),
    (
        "NO_NAMED_ARGUMENTS_CHANGED",
        "The parameters of the method A::m are now passed as named, not positional. Calls written for the old form can fail.",
        Code::ParameterPassingChanged,
        &[("before", "positional"), ("after", "named")],
    ),
    (
        "PARAMETER_REFERENCE_CHANGED",
        "The parameter x of the method A::m is now passed as by-reference, not by-value. Calls written for the old form can fail.",
        Code::ParameterPassingChanged,
        &[
            ("parameter", "x"),
            ("before", "by-value"),
            ("after", "by-reference"),
        ],
    ),
    (
        "PARAMETER_KIND_CHANGED",
        "The parameter x of the method A::m is now passed as variadic, not positional. Calls written for the old form can fail.",
        Code::ParameterPassingChanged,
        &[
            ("parameter", "x"),
            ("before", "positional"),
            ("after", "variadic"),
        ],
    ),
    (
        "PARAMETER_TYPE_CHANGED",
        "The parameter x of the method A::m changed from int to string. Code written for the old type can fail.",
        Code::ParameterTypeChanged,
        &[("parameter", "x"), ("before", "int"), ("after", "string")],
    ),
    (
        "RETURN_REFERENCE_CHANGED",
        "The method A::m changed how it returns its result, from by-reference to by-value. Code that relies on the old form fails.",
        Code::ReturnPassingChanged,
        &[("before", "by-reference"), ("after", "by-value")],
    ),
    (
        "RETURN_TYPE_CHANGED",
        "The method A::m now returns string, not int. Code that expects int fails.",
        Code::ReturnTypeChanged,
        &[("before", "int"), ("after", "string")],
    ),
    (
        "PARAMETER_DECLARATION_REMOVED",
        "The parameter x of the method A::m was removed. Calls that pass it fail.",
        Code::ParameterRemoved,
        &[("parameter", "x")],
    ),
    (
        "PARAMETER_REQUIRED_ADDED",
        "The method A::m has a new parameter y. Calls written for the old signature can fail.",
        Code::ParameterAdded,
        &[("parameter", "y")],
    ),
    (
        "PARAMETER_REQUIRED_CHANGED",
        "The parameter x of the method A::m is now required. Calls without it fail.",
        Code::ParameterMadeRequired,
        &[("parameter", "x")],
    ),
    (
        "INTERFACE_METHOD_ADDED",
        "A now requires the method A::m. Every implementation must add it.",
        Code::MemberRequirementAdded,
        &[("owner", "A")],
    ),
    (
        "INTERFACE_METHOD_ADDED",
        "A now requires the method A::m. Every implementation must add it.",
        Code::MemberRequirementAdded,
        &[("owner", "A")],
    ),
    (
        "FUNCTION_INTERNAL_ADDED",
        "The function f changed from public to @internal. Some outside code can no longer use it as before.",
        Code::AccessReduced,
        &[("before", "public"), ("after", "@internal")],
    ),
    (
        "FUNCTION_REMOVED",
        "The function f was removed. Code that uses it fails.",
        Code::DeclarationRemoved,
        &[],
    ),
    (
        "PROTECTED_DECLARATION_REMOVED",
        "The property A::$p was removed. Code that uses it fails.",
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
