//! Predicates that decide when a type node needs parentheses in its rendered text.

use super::*;

pub(crate) fn is_fn_type(v: &Value) -> bool {
    if st(v, "type") != Some("reflection") {
        return false;
    }
    let d = v.get("declaration").unwrap_or(&Value::Null);
    list(d, "signatures").len() == 1
        && list(d, "children").is_empty()
        && list(d, "indexSignatures").is_empty()
}

pub(crate) fn ty_is(v: &Value, kinds: &[&str]) -> bool {
    st(v, "type").is_some_and(|t| kinds.contains(&t))
}

pub(crate) fn paren_postfix(v: &Value) -> bool {
    is_fn_type(v)
        || ty_is(
            v,
            &[
                "union",
                "intersection",
                "conditional",
                "typeOperator",
                "inferred",
                "optional",
                "rest",
            ],
        )
}

pub(crate) fn paren_union(v: &Value) -> bool {
    is_fn_type(v) || ty_is(v, &["conditional"])
}

pub(crate) fn paren_inter(v: &Value) -> bool {
    is_fn_type(v) || ty_is(v, &["conditional", "union"])
}

pub(crate) fn paren_operand(v: &Value) -> bool {
    is_fn_type(v) || ty_is(v, &["conditional", "union", "intersection"])
}

pub(crate) fn wrap(v: Option<&Value>, need: fn(&Value) -> bool) -> String {
    let Some(v) = v else { return "unknown".into() };
    let t = tt(v);
    if need(v) { format!("({t})") } else { t }
}
