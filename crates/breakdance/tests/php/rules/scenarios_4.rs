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
            "The default of the property A::p changed from 1 to 2. Code that relies on it behaves differently.",
        ),
        (
            "PROPERTY_SCOPE_CHANGED",
            vec![modified(
                member("A", "p", Kind::Property, Vis::Public),
                &["static"],
            )],
            vec![member("A", "p", Kind::Property, Vis::Public)],
            "A::p",
            "The property A::p is no longer static. Code that depends on it being static fails.",
        ),
        (
            "PROPERTY_SCOPE_CHANGED",
            vec![member("A", "p", Kind::Property, Vis::Public)],
            vec![modified(
                member("A", "p", Kind::Property, Vis::Public),
                &["static"],
            )],
            "A::p",
            "The property A::p is now static. Code that uses it through an instance can fail.",
        ),
        (
            "PROPERTY_TYPE_CHANGED",
            vec![typed(member("A", "p", Kind::Property, Vis::Public), "int")],
            vec![typed(
                member("A", "p", Kind::Property, Vis::Public),
                "string",
            )],
            "A::p",
            "The type of the property A::p changed from int to string. Code that expects int fails.",
        ),
        (
            "PROPERTY_VISIBILITY_NARROWED",
            vec![member("A", "p", Kind::Property, Vis::Protected)],
            vec![member("A", "p", Kind::Property, Vis::Private)],
            "A::p",
            "The property A::p changed from protected to private. Some outside code can no longer use it as before.",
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
            "The method A::m is now final. Code that extends or overrides it fails.",
        ),
    ]
}
