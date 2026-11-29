//! Renders type parameters, parameter lists and call signatures to TypeScript text.

use super::*;

pub(crate) fn tparams_text(sig: &Value) -> String {
    let tps = list(sig, "typeParameters");
    if tps.is_empty() {
        return String::new();
    }
    let items: Vec<String> = tps
        .iter()
        .map(|p| {
            let mut s = st(p, "varianceModifier")
                .map(|m| format!("{m} "))
                .unwrap_or_default();
            s += name_of(p);
            if let Some(t) = p.get("type") {
                s += &format!(" extends {}", tt(t));
            }
            if let Some(d) = p.get("default") {
                s += &format!(" = {}", tt(d));
            }
            s
        })
        .collect();
    format!("<{}>", items.join(", "))
}

pub(crate) fn params_text(sig: &Value) -> String {
    list(sig, "parameters")
        .iter()
        .map(|p| {
            let rest = if flag(p, "isRest") { "..." } else { "" };
            let opt = if flag(p, "isOptional") || p.get("defaultValue").is_some() {
                "?"
            } else {
                ""
            };
            match p.get("type") {
                Some(t) => format!("{rest}{}{opt}: {}", name_of(p), tt(t)),
                None => format!("{rest}{}{opt}", name_of(p)),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn sig_text(sig: &Value, arrow: bool) -> String {
    let new = if kind_of(sig) == CONSTRUCTOR_SIGNATURE {
        "new "
    } else {
        ""
    };
    let ret = sig.get("type").map(tt).unwrap_or_else(|| "void".into());
    format!(
        "{new}{}({}){}{ret}",
        tparams_text(sig),
        params_text(sig),
        if arrow { " => " } else { ": " }
    )
}
