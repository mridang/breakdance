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
            "method A::m changed scope: instance -> static",
        ),
        (
            "METHOD_VISIBILITY_REDUCED",
            vec![callable("A", "m", Vis::Public, vec![], None)],
            vec![callable("A", "m", Vis::Private, vec![], None)],
            "A::m",
            "method A::m visibility reduced: public -> private",
        ),
        (
            "PARAMETER_CHANGED_BY_REFERENCE",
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
            "parameter of A::m changed by-reference: x: by-value -> by-reference",
        ),
        (
            "PARAMETER_CHANGED_KIND",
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
            "parameter of A::m changed kind: x: positional -> variadic",
        ),
        (
            "PARAMETER_CHANGED_TYPE",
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
            "parameter of A::m changed type: x: int -> string",
        ),
    ]
}
