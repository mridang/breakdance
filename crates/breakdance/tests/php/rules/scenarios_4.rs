//! Positive scenarios 4 of 7: one old and new pair and the finding each must report.

use super::*;

/// Scenarios 4 of 7, each `(rule id, old symbols, new symbols, symbol, message)`.
pub(crate) fn scenarios_4() -> Vec<Scenario> {
    vec![
        (
            "PROPERTY_DEFAULT_CHANGED",
            vec![valued(member("A", "p", Kind::Property, Vis::Public), "1")],
            vec![valued(member("A", "p", Kind::Property, Vis::Public), "2")],
            "A::p",
            "property A::p default changed: 1 -> 2",
        ),
        (
            "PROPERTY_SCOPE_CHANGED",
            vec![modified(
                member("A", "p", Kind::Property, Vis::Public),
                &["static"],
            )],
            vec![member("A", "p", Kind::Property, Vis::Public)],
            "A::p",
            "property A::p changed scope: static -> instance",
        ),
        (
            "PROPERTY_SCOPE_CHANGED",
            vec![member("A", "p", Kind::Property, Vis::Public)],
            vec![modified(
                member("A", "p", Kind::Property, Vis::Public),
                &["static"],
            )],
            "A::p",
            "property A::p changed scope: instance -> static",
        ),
        (
            "PROPERTY_TYPE_CHANGED",
            vec![typed(member("A", "p", Kind::Property, Vis::Public), "int")],
            vec![typed(
                member("A", "p", Kind::Property, Vis::Public),
                "string",
            )],
            "A::p",
            "property A::p type changed: int -> string",
        ),
        (
            "PROPERTY_VISIBILITY_NARROWED",
            vec![member("A", "p", Kind::Property, Vis::Protected)],
            vec![member("A", "p", Kind::Property, Vis::Private)],
            "A::p",
            "property A::p visibility reduced: protected -> private",
        ),
        (
            "METHOD_FINAL_ADDED",
            vec![callable("A", "m", Vis::Public, vec![], None)],
            vec![{
                let mut s = callable("A", "m", Vis::Public, vec![], None);
                s.modifiers.push("final".into());
                s
            }],
            "A::m",
            "method A::m became final",
        ),
    ]
}
