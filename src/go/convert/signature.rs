//! Fills a symbol's signature from a dump: its parameters, its results and the variadic flag.

use super::context::ConvertContext;
use super::type_ref::type_ref;
use crate::go::dump::SignatureSpec;
use crate::model::*;
use serde_json::{Value, json};

/// Writes the parameters and results of a signature onto the symbol, including the variadic marker.
pub fn fill_signature(cx: &ConvertContext<'_>, s: &mut Symbol, sig: &SignatureSpec) {
    let n = sig.params.len();
    if sig.variadic {
        s.ext.insert("variadic".into(), json!(true));
        if let Some(last) = sig.params.last() {
            s.ext.insert("variadicParamType".into(), json!(last.ty));
        }
    }
    let params = sig
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let variadic = sig.variadic && i + 1 == n;
            let text = if variadic {
                p.ty.strip_prefix("[]").unwrap_or(&p.ty)
            } else {
                &p.ty
            };
            Param {
                name: if p.name.is_empty() {
                    "_".into()
                } else {
                    p.name.clone()
                },
                kind: if variadic {
                    ParamKind::Variadic
                } else {
                    ParamKind::Positional
                },
                ty: Some(type_ref(cx, text)),
                optional: variadic,
                default: None,
            }
        })
        .collect();
    let returns = match sig.results.len() {
        0 => None,
        1 => Some(type_ref(cx, &sig.results[0].ty)),
        _ => {
            let args: Vec<TypeRef> = sig.results.iter().map(|r| type_ref(cx, &r.ty)).collect();
            let text = format!(
                "({})",
                sig.results
                    .iter()
                    .map(|r| r.ty.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            Some(TypeRef {
                text,
                origin: Origin::Unknown,
                target: None,
                args,
                nullable: None,
            })
        }
    };
    if !sig.results.is_empty() {
        let rs: Vec<Value> = sig
            .results
            .iter()
            .map(|r| {
                if r.name.is_empty() {
                    json!({"type": r.ty})
                } else {
                    json!({"name": r.name, "type": r.ty})
                }
            })
            .collect();
        s.ext.insert("results".into(), Value::Array(rs));
    }
    s.signature = Some(Signature {
        params,
        returns,
        throws: vec![],
    });
}
