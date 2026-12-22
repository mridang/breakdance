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
            "The parameter x of the method A::m is now required. Calls without it fail.",
        ),
        (
            "INTERFACE_METHOD_ADDED",
            vec![sym("A", Kind::Interface, Vis::Public)],
            vec![
                sym("A", Kind::Interface, Vis::Public),
                member("A", "m", Kind::Method, Vis::Public),
            ],
            "A::m",
            "A now requires the method A::m. Every implementation must add it.",
        ),
        (
            "INTERFACE_METHOD_ADDED",
            vec![abstract_class("A")],
            vec![
                abstract_class("A"),
                modified(member("A", "m", Kind::Method, Vis::Public), &["abstract"]),
            ],
            "A::m",
            "A now requires the method A::m. Every implementation must add it.",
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
            "The function f changed from public to @internal. Some outside code can no longer use it as before.",
        ),
        (
            "FUNCTION_REMOVED",
            vec![sym("f", Kind::Function, Vis::Public)],
            vec![],
            "f",
            "The function f was removed. Code that uses it fails.",
        ),
        (
            "PROTECTED_DECLARATION_REMOVED",
            vec![
                class("A"),
                member("A", "$p", Kind::Property, Vis::Protected),
            ],
            vec![class("A")],
            "A::$p",
            "The property A::$p was removed. Code that uses it fails.",
        ),
        (
            "PARAMETER_DEFAULT_CHANGED",
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![ModelParam {
                    name: "a".into(),
                    kind: ParamKind::Positional,
                    ty: None,
                    optional: true,
                    default: Some("1".into()),
                }],
                None,
            )],
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![ModelParam {
                    name: "a".into(),
                    kind: ParamKind::Positional,
                    ty: None,
                    optional: true,
                    default: Some("2".into()),
                }],
                None,
            )],
            "A::m",
            "The default of a in the method A::m changed from 1 to 2. Calls that omit it behave differently.",
        ),
        (
            "PARAMETER_NAME_CHANGED",
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("a", ParamKind::Positional, None)],
                None,
            )],
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("b", ParamKind::Positional, None)],
                None,
            )],
            "A::m",
            "A parameter of the method A::m was renamed from a to b. Calls that use the old name fail.",
        ),
        (
            "NO_NAMED_ARGUMENTS_CHANGED",
            vec![{
                let mut s = callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("a", ParamKind::Positional, None)],
                    None,
                );
                s.ext
                    .insert("no_named_arguments".into(), serde_json::json!(true));
                s
            }],
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![param("a", ParamKind::Positional, None)],
                None,
            )],
            "A::m",
            "The parameters of the method A::m are now passed as named, not positional. Calls written for the old form can fail.",
        ),
        (
            "METHOD_PARAMETER_ADDED",
            vec![callable("A", "m", Vis::Public, vec![], None)],
            vec![callable(
                "A",
                "m",
                Vis::Public,
                vec![ModelParam {
                    name: "options".into(),
                    kind: ParamKind::Positional,
                    ty: None,
                    optional: true,
                    default: Some("[]".into()),
                }],
                None,
            )],
            "A::m",
            "The method A::m has a new parameter options. Code that implements or overrides it fails.",
        ),
        (
            "METHOD_PARAMETER_TYPE_WIDENED",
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
                vec![param("x", ParamKind::Positional, Some("int|string"))],
                None,
            )],
            "A::m",
            "The parameter x of the method A::m changed from int to int|string. Code written for the old type can fail.",
        ),
        (
            "ENUM_BACKING_TYPE_CHANGED",
            vec![enumeration("A", Some("string"))],
            vec![enumeration("A", Some("int"))],
            "A",
            "The type of the enum A changed from string to int. Code that expects string fails.",
        ),
    ]
}
