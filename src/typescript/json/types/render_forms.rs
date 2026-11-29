//! Renders the structured type forms: named tuple members, conditionals, mapped, template, predicate and inferred types.

use super::*;

/// A named tuple member, `name?: type`.
pub(crate) fn named_tuple_text(v: &Value) -> String {
    format!(
        "{}{}: {}",
        name_of(v),
        if v.get("isOptional")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            "?"
        } else {
            ""
        },
        v.get("element").map(tt).unwrap_or_default()
    )
}

/// A conditional type, `A extends B ? C : D`.
pub(crate) fn conditional_text(v: &Value) -> String {
    format!(
        "{} extends {} ? {} : {}",
        wrap(v.get("checkType"), paren_union),
        wrap(v.get("extendsType"), paren_union),
        v.get("trueType").map(tt).unwrap_or_default(),
        v.get("falseType").map(tt).unwrap_or_default()
    )
}

/// A mapped type, with its readonly and optional modifiers and an optional `as` clause.
pub(crate) fn mapped_text(v: &Value) -> String {
    let ro = match st(v, "readonlyModifier") {
        Some("+") => "readonly ",
        Some("-") => "-readonly ",
        _ => "",
    };
    let opt = match st(v, "optionalModifier") {
        Some("+") => "?",
        Some("-") => "-?",
        _ => "",
    };
    let as_ = v
        .get("nameType")
        .map(|n| format!(" as {}", tt(n)))
        .unwrap_or_default();
    format!(
        "{{ {ro}[{} in {}{as_}]{opt}: {} }}",
        st(v, "parameter").unwrap_or("K"),
        v.get("parameterType").map(tt).unwrap_or_default(),
        v.get("templateType").map(tt).unwrap_or_default()
    )
}

/// A template literal type, `` `head${T}tail` ``.
pub(crate) fn template_text(v: &Value) -> String {
    let mut s = format!("`{}", st(v, "head").unwrap_or(""));
    for pair in list(v, "tail") {
        let p = pair.as_array().map(Vec::as_slice).unwrap_or(&[]);
        s += &format!(
            "${{{}}}{}",
            p.first().map(tt).unwrap_or_default(),
            p.get(1).and_then(Value::as_str).unwrap_or("")
        );
    }
    s + "`"
}

/// A type predicate, `asserts x is T` or `x is T`.
pub(crate) fn predicate_text(v: &Value) -> String {
    let asserts = v.get("asserts").and_then(Value::as_bool).unwrap_or(false);
    let mut s = if asserts {
        "asserts ".to_string()
    } else {
        String::new()
    };
    s += name_of(v);
    if let Some(t) = v.get("targetType") {
        s += &format!(" is {}", tt(t));
    }
    s
}

/// An inferred type variable, `infer X` or `infer X extends C`.
pub(crate) fn inferred_text(v: &Value) -> String {
    let mut s = format!("infer {}", name_of(v));
    if let Some(c) = v.get("constraint") {
        s += &format!(" extends {}", tt(c));
    }
    s
}
