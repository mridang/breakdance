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
            "The method A::m changed how it returns its result, from by-reference to by-value. Code that relies on the old form fails.",
        ),
        (
            "RETURN_TYPE_CHANGED",
            vec![callable("A", "m", Vis::Public, vec![], Some("int"))],
            vec![callable("A", "m", Vis::Public, vec![], Some("string"))],
            "A::m",
            "The method A::m now returns string, not int. Code that expects int fails.",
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
            "The method A::m is now abstract. Code that creates or calls it directly fails, and subclasses must implement it.",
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
            "The parameter x of the method A::m was removed. Calls that pass it fail.",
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
            "The method A::m has a new parameter y. Calls written for the old signature can fail.",
        ),
    ]
}
