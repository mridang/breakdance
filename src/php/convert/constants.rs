//! The class constants of one class-like entry: visibility, modifiers, native type, value and the
//! docblock type read into `ext`.

use crate::model::*;
use crate::php::convert::base::*;
use crate::php::convert::ctx::*;
use crate::php::convert::ext::*;
use crate::php::convert::visibility::*;
use crate::php::input::Class;
use serde_json::Value;

/// The class constants of one class-like entry. `class_scope` holds the class's type parameters.
pub(crate) fn constants(ctx: &Ctx, c: &Class, ns: &str, class_scope: &[String]) -> Vec<Symbol> {
    let mut out = vec![];
    for k in &c.constants {
        let (mut s, d) = base_symbol(
            format!("{}::{}", c.name, k.name),
            Kind::Constant,
            &k.name,
            Some(&c.name),
            &k.doc_comment,
            k.deprecated,
        );
        s.visibility = vis(&k.visibility);
        if k.is_final {
            s.modifiers.push("final".into());
        }
        s.ty = k.ty.as_ref().map(|t| native_ty(ctx, t, ns));
        raw_ext(&mut s, &k.visibility, &k.doc_comment, k.ty.as_ref(), None);
        for (key, v) in [("final", k.is_final), ("deprecated", k.deprecated)] {
            if v {
                s.ext.insert(key.into(), Value::Bool(true));
            }
        }
        s.value = Some(k.value.render());
        if let Some(v) = d
            .doc
            .as_ref()
            .and_then(|d| d.tags.iter().find(|t| t.name == "var"))
            .and_then(|t| doc_type_ext(ctx, &t.body, ns, class_scope))
        {
            s.ext.insert("doc_type".into(), v);
        }
        out.push(s);
    }
    out
}
