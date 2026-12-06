//! Positive scenarios 7 of 7: one old and new pair and the finding each must report.

use super::*;

/// Scenarios 7 of 7, each `(rule id, old symbols, new symbols, symbol, message)`.
pub(crate) fn scenarios_7() -> Vec<Scenario> {
    vec![
        (
            "PARAMETER_REQUIRED_CHANGED",
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![{
                    let mut p = param("x", ParamKind::Positional, None);
                    p.optional = true;
                    p
                }],
                None,
            )],
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("x", ParamKind::Positional, None)],
                None,
            )],
            "A::m",
            "parameter of A::m became required: x",
        ),
        (
            "INTERFACE_METHOD_ADDED",
            vec![sym("A", Kind::Interface, Vis::Public)],
            vec![
                sym("A", Kind::Interface, Vis::Public),
                member("A", "m", Kind::Method, Vis::Public),
            ],
            "A::m",
            "method A::m was added to an interface",
        ),
        (
            "FUNCTION_INTERNAL_ADDED",
            vec![sym("f", Kind::Function, Vis::Public)],
            vec![{
                let mut s = sym("f", Kind::Function, Vis::Public);
                s.internal = true;
                s
            }],
            "f",
            "f became @internal",
        ),
        (
            "FUNCTION_REMOVED",
            vec![sym("f", Kind::Function, Vis::Public)],
            vec![],
            "f",
            "function f was removed or marked @internal",
        ),
        (
            "PROTECTED_DECLARATION_REMOVED",
            vec![
                class("A"),
                member("A", "$p", Kind::Property, Vis::Protected),
            ],
            vec![class("A")],
            "A::$p",
            "protected Property A::$p was removed",
        ),
    ]
}
