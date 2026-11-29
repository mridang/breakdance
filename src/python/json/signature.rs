//! Builds the signature of a function: its parameters with their kinds, annotations and defaults.

use super::*;

/// Adds the modifiers a label or decorator names (async, classmethod, static, abstract, final,
/// override, cached), then sorts and de-duplicates them.
pub(super) fn add_modifiers(s: &mut Symbol, lbl: &[&str], dec_names: &[String]) {
    let has = |n: &str| dec_names.iter().any(|d| d == n);
    for (cond, m) in [
        (lbl.contains(&"async"), "async"),
        (
            lbl.contains(&"classmethod") || has("classmethod"),
            "classmethod",
        ),
        (
            lbl.contains(&"staticmethod") || has("staticmethod"),
            "static",
        ),
        (
            lbl.contains(&"abstractmethod") || has("abstractmethod"),
            "abstract",
        ),
        (has("final"), "final"),
        (has("override"), "override"),
        (has("cached_property"), "cached"),
    ] {
        if cond {
            s.modifiers.push(m.to_string());
        }
    }
    s.modifiers.sort();
    s.modifiers.dedup();
}

impl<'a> Ctx<'a> {
    /// The signature of a callable: each parameter with its kind, annotation and default, and the
    /// return type. The first parameter is dropped when it is the receiver of an instance method.
    pub(super) fn signature(
        &mut self,
        scope: &str,
        node: &Value,
        drop_first: bool,
        returns: Option<TypeRef>,
    ) -> Signature {
        let mut params = Vec::new();
        for (i, p) in node
            .get("parameters")
            .and_then(Value::as_array)
            .map(|a| a.as_slice())
            .unwrap_or(&[])
            .iter()
            .enumerate()
        {
            if i == 0 && drop_first {
                continue;
            }
            let kind = match p["kind"].as_str() {
                Some("positional-only") => ParamKind::PositionalOnly,
                Some("keyword-only") => ParamKind::KeywordOnly,
                Some("variadic positional") => ParamKind::Variadic,
                Some("variadic keyword") => ParamKind::KeywordVariadic,
                _ => ParamKind::Positional,
            };
            let default = match &p["default"] {
                Value::Null => None,
                d => Some(self.text(d)),
            };
            let optional = default.is_some()
                || matches!(kind, ParamKind::Variadic | ParamKind::KeywordVariadic);
            params.push(Param {
                name: p["name"].as_str().unwrap_or("").to_string(),
                kind,
                ty: self.type_ref(scope, &p["annotation"]),
                optional,
                default,
            });
        }
        Signature {
            params,
            returns,
            throws: vec![],
        }
    }
}
