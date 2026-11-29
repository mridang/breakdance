//! The member symbols of one class-like entry that are not methods: enum cases and class
//! constants, each with its visibility, modifiers, native type and raw input fields.

use super::attrs::*;
use super::base::*;
use super::ctx::*;
use super::ext::*;
use super::input::*;
use super::literal::*;
use crate::model::*;
use serde_json::json;

/// The enum cases of one class-like entry, each an `EnumCase` symbol whose value is the case value
/// as PHP source text.
pub(crate) fn enum_cases(c: &Class) -> Vec<Symbol> {
    let mut out = vec![];
    for k in &c.cases {
        let id = format!("{}::{}", c.name, k.name);
        let mut s = Symbol::new(id, Kind::EnumCase, &k.name);
        s.parent = Some(c.name.clone());
        s.visibility = Visibility::Public;
        if !k.value.is_null() {
            s.value = Some(php_literal(&k.value));
        }
        out.push(s);
    }
    out
}

/// The class constants of one class-like entry, with their docblock type read into `ext`.
pub(crate) fn constants(ctx: &Ctx, c: &Class, ns: &str) -> Vec<Symbol> {
    let mut out = vec![];
    for k in &c.constants {
        let (mut s, d) = base_symbol(
            format!("{}::{}", c.name, k.name),
            Kind::Constant,
            &k.name,
            Some(&c.name),
            &k.doc_comment,
            k.deprecated,
            &k.attributes,
        );
        s.visibility = vis(&k.visibility);
        if k.is_final {
            s.modifiers.push("final".into());
        }
        s.ty = k.ty.as_ref().map(|t| native_ty(ctx, t, ns));
        raw_ext(&mut s, &k.visibility, &k.doc_comment, k.ty.as_ref(), None);
        for (key, v) in [("final", k.is_final), ("deprecated", k.deprecated)] {
            if v {
                s.ext.insert(key.into(), json!(true));
            }
        }
        s.value = Some(php_literal(&k.value));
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
