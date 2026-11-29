//! Renders TypeDoc declaration literals and index signatures to TypeScript object text.

use super::*;

pub(crate) fn decl_text(d: &Value) -> String {
    let sigs = list(d, "signatures");
    let children = list(d, "children");
    let idx = list(d, "indexSignatures");
    if children.is_empty() && idx.is_empty() {
        return match sigs.len() {
            0 => "{}".into(),
            1 => sig_text(&sigs[0], true),
            _ => obj_text(sigs.iter().map(|s| sig_text(s, false)).collect()),
        };
    }
    let mut parts = vec![];
    for c in children {
        let ro = if flag(c, "isReadonly") {
            "readonly "
        } else {
            ""
        };
        let opt = if flag(c, "isOptional") { "?" } else { "" };
        let n = name_of(c);
        if !list(c, "signatures").is_empty() {
            for s in list(c, "signatures") {
                parts.push(format!("{n}{opt}{}", sig_text(s, false)));
            }
        } else if c.get("getSignature").is_some() || c.get("setSignature").is_some() {
            if let Some(g) = c.get("getSignature") {
                parts.push(format!("get {n}{}", sig_text(g, false)));
            }
            if let Some(s) = c.get("setSignature") {
                parts.push(format!("set {n}{}", sig_text(s, false)));
            }
        } else {
            parts.push(format!(
                "{ro}{n}{opt}: {}",
                c.get("type").map(tt).unwrap_or_else(|| "any".into())
            ));
        }
    }
    parts.extend(sigs.iter().map(|s| sig_text(s, false)));
    parts.extend(idx.iter().map(index_text));
    obj_text(parts)
}

pub(crate) fn obj_text(parts: Vec<String>) -> String {
    format!("{{ {} }}", parts.join("; "))
}

pub(crate) fn index_text(s: &Value) -> String {
    format!(
        "[{}]: {}",
        params_text(s),
        s.get("type").map(tt).unwrap_or_else(|| "any".into())
    )
}
