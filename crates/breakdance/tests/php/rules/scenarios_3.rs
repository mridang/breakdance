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
            "constant A::X changed value: 1 -> '1'",
        ),
        (
            "CONSTANT_FINAL_ADDED",
            vec![member("A", "X", Kind::Constant, Vis::Public)],
            vec![modified(
                member("A", "X", Kind::Constant, Vis::Public),
                &["final"],
            )],
            "A::X",
            "constant A::X became final",
        ),
        (
            "CONSTANT_VISIBILITY_NARROWED",
            vec![member("A", "X", Kind::Constant, Vis::Public)],
            vec![member("A", "X", Kind::Constant, Vis::Protected)],
            "A::X",
            "constant A::X visibility reduced: public -> protected",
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
            "A::p became @internal",
        ),
        (
            "PROPERTY_READONLY_ADDED",
            vec![typed(member("A", "p", Kind::Property, Vis::Public), "int")],
            vec![modified(
                typed(member("A", "p", Kind::Property, Vis::Public), "int"),
                &["readonly"],
            )],
            "A::p",
            "property A::p became readonly",
        ),
    ]
}
