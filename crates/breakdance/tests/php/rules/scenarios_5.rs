//! Positive scenarios 5 of 7: one old and new pair and the finding each must report.

use super::*;

/// Scenarios 5 of 7, each `(rule id, old symbols, new symbols, symbol, message)`.
pub(crate) fn scenarios_5() -> Vec<Scenario> {
    vec![
        (
            "METHOD_SCOPE_CHANGED",
            vec![callable("A", "m", Vis::Public, vec![], None)],
            vec![{
                let mut s = callable("A", "m", Vis::Public, vec![], None);
                s.modifiers.push("static".into());
                s
            }],
            "A::m",
            "The method A::m is now static. Code that uses it through an instance can fail.",
        ),
        (
            "METHOD_SCOPE_CHANGED",
            vec![{
                let mut s = callable("A", "m", Vis::Public, vec![], None);
                s.modifiers.push("static".into());
                s
            }],
            vec![callable("A", "m", Vis::Public, vec![], None)],
            "A::m",
            "The method A::m is no longer static. Code that depends on it being static fails.",
        ),
        (
            "METHOD_VISIBILITY_NARROWED",
            vec![callable("A", "m", Vis::Public, vec![], None)],
            vec![callable("A", "m", Vis::Private, vec![], None)],
            "A::m",
            "The method A::m changed from public to private. Some outside code can no longer use it as before.",
        ),
        (
            "PARAMETER_REFERENCE_CHANGED",
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("x", ParamKind::Positional, None)],
                None,
            )],
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("x", ParamKind::ByRef, None)],
                None,
            )],
            "A::m",
            "The parameter x of the method A::m is now passed as by-reference, not by-value. Calls written for the old form can fail.",
        ),
        (
            "PARAMETER_KIND_CHANGED",
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("x", ParamKind::Positional, None)],
                None,
            )],
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("x", ParamKind::Variadic, None)],
                None,
            )],
            "A::m",
            "The parameter x of the method A::m is now passed as variadic, not positional. Calls written for the old form can fail.",
        ),
        (
            "PARAMETER_TYPE_CHANGED",
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("x", ParamKind::Positional, Some("int"))],
                None,
            )],
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("x", ParamKind::Positional, Some("string"))],
                None,
            )],
            "A::m",
            "The parameter x of the method A::m changed from int to string. Code written for the old type can fail.",
        ),
    ]
}
