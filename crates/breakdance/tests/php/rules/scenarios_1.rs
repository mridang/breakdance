//! Positive scenarios 1 of 7: one old and new pair and the finding each must report.

use super::*;

/// Scenarios 1 of 7, each `(rule id, old symbols, new symbols, symbol, message)`.
pub(crate) fn scenarios_1() -> Vec<Scenario> {
    vec![
        (
            "TYPE_SUPERTYPE_REMOVED",
            vec![class("A"), extending(class("B"), "A")],
            vec![class("A"), class("B")],
            "B",
            "The class B no longer extends or implements A. Code that uses it that way fails.",
        ),
        (
            "CLASS_ABSTRACT_ADDED",
            vec![class("A")],
            vec![abstract_class("A")],
            "A",
            "The class A is now abstract. Code that creates or calls it directly fails, and subclasses must implement it.",
        ),
        (
            "CLASS_FINAL_ADDED",
            vec![class("A")],
            vec![modified(class("A"), &["final"])],
            "A",
            "The class A is now final. Code that extends or overrides it fails.",
        ),
        (
            "CLASS_TO_INTERFACE",
            vec![class("A")],
            vec![sym("A", Kind::Interface, Vis::Public)],
            "A",
            "A changed kind from class to interface. Code that relies on the old kind fails.",
        ),
        (
            "CLASS_TO_TRAIT",
            vec![class("A")],
            vec![sym("A", Kind::Trait, Vis::Public)],
            "A",
            "A changed kind from class to trait. Code that relies on the old kind fails.",
        ),
    ]
}
