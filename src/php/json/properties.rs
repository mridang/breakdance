//! The property symbols of one class-like entry: visibility, static and readonly modifiers,
//! native type, default value, promotion and the docblock type read into `ext`.

use super::attrs::*;
use super::base::*;
use super::ctx::*;
use super::ext::*;
use super::input::*;
use super::literal::*;
use crate::model::*;
use serde_json::json;

/// The properties of one class-like entry, each a `Property` symbol keyed by its `$name`.
pub(crate) fn properties(ctx: &Ctx, c: &Class, ns: &str) -> Vec<Symbol> {
    let mut out = vec![];
    for p in &c.properties {
        let (mut s, d) = base_symbol(
            format!("{}::${}", c.name, p.name),
            Kind::Property,
            &p.name,
            Some(&c.name),
            &p.doc_comment,
            p.deprecated,
            &p.attributes,
        );
        s.visibility = vis(&p.visibility);
        if p.is_static {
            s.modifiers.push("static".into());
        }
        if p.readonly {
            s.modifiers.push("readonly".into());
        }
        s.ty = p.ty.as_ref().map(|t| native_ty(ctx, t, ns));
        raw_ext(&mut s, &p.visibility, &p.doc_comment, p.ty.as_ref(), None);
        for (key, v) in [
            ("static", p.is_static),
            ("readonly", p.readonly),
            ("has_default", p.has_default),
            ("deprecated", p.deprecated),
        ] {
            if v {
                s.ext.insert(key.into(), json!(true));
            }
        }
        if p.has_default {
            s.value = Some(php_literal(&p.default));
        }
        if p.promoted {
            s.ext.insert("promoted".into(), json!(true));
        }
        if let Some(v) = d
            .doc
            .as_ref()
            .and_then(|d| d.tags.iter().find(|t| t.name == "var"))
            .and_then(|t| doc_type_ext(ctx, &t.body, ns))
        {
            s.ext.insert("doc_type".into(), v);
        }
        out.push(s);
    }
    out
}
