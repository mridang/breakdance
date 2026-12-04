//! The property symbols of one class-like entry: visibility, static and readonly modifiers, default
//! value and the docblock type read into `ext`.

use crate::model::*;
use crate::php::convert::base::*;
use crate::php::convert::ctx::*;
use crate::php::convert::ext::*;
use crate::php::convert::visibility::*;
use crate::php::input::Class;
use serde_json::Value;

/// The properties of one class-like entry, each a `Property` symbol keyed by its `$name`.
/// `class_scope` holds the class's type parameters.
pub(crate) fn properties(ctx: &Ctx, c: &Class, ns: &str, class_scope: &[String]) -> Vec<Symbol> {
    let mut out = vec![];
    for p in &c.properties {
        let (mut s, d) = base_symbol(
            format!("{}::${}", c.name, p.name),
            Kind::Property,
            &p.name,
            Some(&c.name),
            &p.doc_comment,
            p.deprecated,
        );
        s.visibility = vis(&p.visibility);
        if p.is_static {
            s.modifiers.push("static".into());
        }
        if p.readonly {
            s.modifiers.push("readonly".into());
        }
        raw_ext(&mut s, &p.visibility, &p.doc_comment, None, None);
        for (key, v) in [
            ("static", p.is_static),
            ("readonly", p.readonly),
            ("has_default", p.has_default),
            ("deprecated", p.deprecated),
        ] {
            if v {
                s.ext.insert(key.into(), Value::Bool(true));
            }
        }
        if p.has_default {
            s.value = Some(p.default.render());
        }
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
