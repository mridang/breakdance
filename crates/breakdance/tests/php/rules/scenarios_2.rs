//! Positive scenarios 2 of 7: one old and new pair and the finding each must report.

use super::*;

/// Scenarios 2 of 7, each `(rule id, old symbols, new symbols, symbol, message)`.
pub(crate) fn scenarios_2() -> Vec<Scenario> {
    vec![
        (
            "CLASS_INTERNAL_ADDED",
            vec![class("A")],
            vec![{
                let mut s = class("A");
                s.internal = true;
                s
            }],
            "A",
            "The class A changed from public to @internal. Some outside code can no longer use it as before.",
        ),
        (
            "INTERFACE_TO_CLASS",
            vec![sym("A", Kind::Interface, Vis::Public)],
            vec![class("A")],
            "A",
            "A changed kind from interface to class. Code that relies on the old kind fails.",
        ),
        (
            "INTERFACE_TO_TRAIT",
            vec![sym("A", Kind::Interface, Vis::Public)],
            vec![sym("A", Kind::Trait, Vis::Public)],
            "A",
            "A changed kind from interface to trait. Code that relies on the old kind fails.",
        ),
        (
            "TRAIT_TO_CLASS",
            vec![sym("A", Kind::Trait, Vis::Public)],
            vec![class("A")],
            "A",
            "A changed kind from trait to class. Code that relies on the old kind fails.",
        ),
        (
            "TRAIT_TO_INTERFACE",
            vec![sym("A", Kind::Trait, Vis::Public)],
            vec![sym("A", Kind::Interface, Vis::Public)],
            "A",
            "A changed kind from trait to interface. Code that relies on the old kind fails.",
        ),
    ]
}
