//! Renders a TypeDoc type node to the TypeScript text used in ids and signatures, by node kind.

use super::*;

/// Renders a type node as TypeScript text. Nodes the renderer does not know print their `name`.
pub(crate) fn tt(v: &Value) -> String {
    match st(v, "type").unwrap_or("") {
        "intrinsic" => name_of(v).to_string(),
        "literal" => lit(v.get("value")),
        "reference" => reference_text(v),
        "array" => format!("{}[]", wrap(v.get("elementType"), paren_postfix)),
        "union" => join_types(v, " | ", paren_union),
        "intersection" => join_types(v, " & ", paren_inter),
        "tuple" => format!(
            "[{}]",
            list(v, "elements")
                .iter()
                .map(tt)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        "namedTupleMember" => named_tuple_text(v),
        "optional" => format!("{}?", wrap(v.get("elementType"), paren_postfix)),
        "rest" => format!("...{}", v.get("elementType").map(tt).unwrap_or_default()),
        "reflection" => decl_text(v.get("declaration").unwrap_or(&Value::Null)),
        "conditional" => conditional_text(v),
        "mapped" => mapped_text(v),
        "indexedAccess" => format!(
            "{}[{}]",
            wrap(v.get("objectType"), paren_postfix),
            v.get("indexType").map(tt).unwrap_or_default()
        ),
        "typeOperator" => format!(
            "{} {}",
            st(v, "operator").unwrap_or(""),
            wrap(v.get("target"), paren_operand)
        ),
        "templateLiteral" => template_text(v),
        "predicate" => predicate_text(v),
        "query" => format!("typeof {}", v.get("queryType").map(tt).unwrap_or_default()),
        "inferred" => inferred_text(v),
        _ => st(v, "name").unwrap_or("unknown").to_string(),
    }
}

/// Joins the member types of a union or intersection with `sep`, wrapping those that need parentheses.
fn join_types(v: &Value, sep: &str, need: fn(&Value) -> bool) -> String {
    list(v, "types")
        .iter()
        .map(|t| wrap(Some(t), need))
        .collect::<Vec<_>>()
        .join(sep)
}

/// A reference with its type arguments, `Name<A, B>`.
fn reference_text(v: &Value) -> String {
    let mut s = name_of(v).to_string();
    let a = list(v, "typeArguments");
    if !a.is_empty() {
        s += &format!("<{}>", a.iter().map(tt).collect::<Vec<_>>().join(", "));
    }
    s
}
