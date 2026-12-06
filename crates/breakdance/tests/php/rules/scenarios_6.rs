//! Positive scenarios 6 of 7: one old and new pair and the finding each must report.

use super::*;

/// Scenarios 6 of 7, each `(rule id, old symbols, new symbols, symbol, message)`.
pub(crate) fn scenarios_6() -> Vec<Scenario> {
    vec![
        (
            "RETURN_REFERENCE_CHANGED",
            vec![by_ref_returning(callable(
                "A",
                "m",
                Vis::Public,
                vec![],
                None,
            ))],
            vec![callable("A", "m", Vis::Public, vec![], None)],
            "A::m",
            "return of A::m changed by-reference: by-reference -> by-value",
        ),
        (
            "RETURN_TYPE_CHANGED",
            vec![callable("A", "m", Vis::Public, vec![], Some("int"))],
            vec![callable("A", "m", Vis::Public, vec![], Some("string"))],
            "A::m",
            "return type of A::m changed: int -> string",
        ),
        (
            "METHOD_ABSTRACT_ADDED",
            vec![callable("A", "m", Vis::Public, vec![], None)],
            vec![{
                let mut s = callable("A", "m", Vis::Public, vec![], None);
                s.modifiers.push("abstract".into());
                s
            }],
            "A::m",
            "method A::m became abstract",
        ),
        (
            "PARAMETER_DECLARATION_REMOVED",
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![
                    param("x", ParamKind::Positional, None),
                    param("y", ParamKind::Positional, None),
                ],
                None,
            )],
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("y", ParamKind::Positional, None)],
                None,
            )],
            "A::m",
            "parameter of A::m removed: x",
        ),
        (
            "PARAMETER_REQUIRED_ADDED",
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
                vec![
                    param("x", ParamKind::Positional, None),
                    param("y", ParamKind::Positional, None),
                ],
                None,
            )],
            "A::m",
            "required parameter added to A::m: y",
        ),
    ]
}
