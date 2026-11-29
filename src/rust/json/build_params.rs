//! Rustdoc JSON conversion of the parameters of a function: the receiver and the typed inputs.

use crate::model::{Param, ParamKind, Symbol};
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    pub(crate) fn build_params(
        &self,
        inputs: &[Value],
        has_self: bool,
        sig: &Value,
        s: &mut Symbol,
    ) -> Vec<Param> {
        let mut params = vec![];
        for (i, p) in inputs.iter().enumerate() {
            if i == 0 && has_self {
                let ty = &p[1];
                let (rk, text) = match tagged(ty) {
                    Some(("generic", n)) if st(n) == "Self" => ("value", "self".to_string()),
                    Some(("borrowed_ref", r))
                        if tagged(&r["type"]) == Some(("generic", &json!("Self"))) =>
                    {
                        let lt = r["lifetime"]
                            .as_str()
                            .map(|l| format!("{l} "))
                            .unwrap_or_default();
                        if r["is_mutable"].as_bool() == Some(true) {
                            ("ref_mut", format!("&{lt}mut self"))
                        } else {
                            ("ref", format!("&{lt}self"))
                        }
                    }
                    _ => ("typed", format!("self: {}", self.render_type(ty))),
                };
                s.ext
                    .insert("self_receiver".into(), json!({"kind": rk, "text": text}));
                continue;
            }
            params.push(Param {
                name: st(&p[0]).to_string(),
                kind: ParamKind::Positional,
                ty: Some(self.tref(&p[1])),
                optional: false,
                default: None,
            });
        }
        if sig["is_c_variadic"].as_bool() == Some(true) {
            params.push(Param {
                name: "...".into(),
                kind: ParamKind::Variadic,
                ty: None,
                optional: false,
                default: None,
            });
        }
        params
    }
}
