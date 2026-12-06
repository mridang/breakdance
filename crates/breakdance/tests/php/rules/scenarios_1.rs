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
            "B no longer has the ancestor A",
        ),
        (
            "CLASS_ABSTRACT_ADDED",
            vec![class("A")],
            vec![abstract_class("A")],
            "A",
            "class A became abstract",
        ),
        (
            "CLASS_FINAL_ADDED",
            vec![class("A")],
            vec![modified(class("A"), &["final"])],
            "A",
            "class A became final",
        ),
        (
            "CLASS_TO_INTERFACE",
            vec![class("A")],
            vec![sym("A", Kind::Interface, Vis::Public)],
            "A",
            "class A became an interface",
        ),
        (
            "CLASS_TO_TRAIT",
            vec![class("A")],
            vec![sym("A", Kind::Trait, Vis::Public)],
            "A",
            "class A became a trait",
        ),
    ]
}
