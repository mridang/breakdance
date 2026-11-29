//! Positive scenarios 2 of 7: one old and new pair and the finding each must report.

use super::*;

/// Scenarios 2 of 7, each `(rule id, old symbols, new symbols, symbol, message)`.
pub(crate) fn scenarios_2() -> Vec<Scenario> {
    vec![
        (
            "CLASS_BECAME_INTERNAL",
            vec![class("A")],
            vec![{
                let mut s = class("A");
                s.internal = true;
                s
            }],
            "A",
            "A became @internal",
        ),
        (
            "INTERFACE_BECAME_CLASS",
            vec![sym("A", Kind::Interface, Vis::Public)],
            vec![class("A")],
            "A",
            "interface A became a class",
        ),
        (
            "INTERFACE_BECAME_TRAIT",
            vec![sym("A", Kind::Interface, Vis::Public)],
            vec![sym("A", Kind::Trait, Vis::Public)],
            "A",
            "interface A became a trait",
        ),
        (
            "TRAIT_BECAME_CLASS",
            vec![sym("A", Kind::Trait, Vis::Public)],
            vec![class("A")],
            "A",
            "trait A became a class",
        ),
        (
            "TRAIT_BECAME_INTERFACE",
            vec![sym("A", Kind::Trait, Vis::Public)],
            vec![sym("A", Kind::Interface, Vis::Public)],
            "A",
            "trait A became an interface",
        ),
    ]
}
