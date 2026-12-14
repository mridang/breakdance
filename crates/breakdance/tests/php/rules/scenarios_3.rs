//! Positive scenarios 3 of 7: one old and new pair and the finding each must report.

use super::*;

/// Scenarios 3 of 7, each `(rule id, old symbols, new symbols, symbol, message)`.
pub(crate) fn scenarios_3() -> Vec<Scenario> {
    vec![
        (
            "CONSTANT_VALUE_CHANGED",
            vec![valued(member("A", "X", Kind::Constant, Vis::Public), "1")],
            vec![valued(member("A", "X", Kind::Constant, Vis::Public), "'1'")],
            "A::X",
            "The value of the constant A::X changed from 1 to '1'. Programs behave differently.",
        ),
        (
            "CONSTANT_FINAL_ADDED",
            vec![member("A", "X", Kind::Constant, Vis::Public)],
            vec![modified(
                member("A", "X", Kind::Constant, Vis::Public),
                &["final"],
            )],
            "A::X",
            "The constant A::X is now final. Code that writes to it fails.",
        ),
        (
            "CONSTANT_VISIBILITY_NARROWED",
            vec![member("A", "X", Kind::Constant, Vis::Public)],
            vec![member("A", "X", Kind::Constant, Vis::Protected)],
            "A::X",
            "The constant A::X changed from public to protected. Some outside code can no longer use it as before.",
        ),
        (
            "PROPERTY_INTERNAL_ADDED",
            vec![member("A", "p", Kind::Property, Vis::Public)],
            vec![{
                let mut s = member("A", "p", Kind::Property, Vis::Public);
                s.internal = true;
                s
            }],
            "A::p",
            "The property A::p changed from public to @internal. Some outside code can no longer use it as before.",
        ),
        (
            "PROPERTY_READONLY_ADDED",
            vec![typed(member("A", "p", Kind::Property, Vis::Public), "int")],
            vec![modified(
                typed(member("A", "p", Kind::Property, Vis::Public), "int"),
                &["readonly"],
            )],
            "A::p",
            "The property A::p is now read-only. Code that writes to it fails.",
        ),
    ]
}
