//! The class-level symbol of one class-like entry: kind, modifiers, docs and template parameters,
//! with the input fields kept in `ext`.

use crate::model::*;
use crate::php::convert::base::*;
use crate::php::convert::ctx::*;
use crate::php::convert::ext::*;
use crate::php::convert::templates::*;
use crate::php::input::{Class, ClassKind};
use serde_json::Value;

/// Builds the symbol of one class-like entry.
pub(crate) fn class_symbol(ctx: &Ctx, c: &Class, ns: &str) -> Symbol {
    let short = c.name.rsplit('\\').next().unwrap_or(&c.name);
    let kind = match c.kind {
        ClassKind::Class => Kind::Class,
        ClassKind::Interface => Kind::Interface,
        ClassKind::Trait => Kind::Trait,
        ClassKind::Enum => Kind::Enum,
    };
    let (mut cs, cdoc) = base_symbol(c.name.clone(), kind, short, None, &c.doc_comment, false);
    cs.visibility = Visibility::Public;
    if c.is_abstract && kind == Kind::Class {
        cs.modifiers.push("abstract".into());
    }
    if c.is_final {
        cs.modifiers.push("final".into());
    }
    if let Some(f) = &c.file {
        cs.ext.insert("file".into(), Value::String(f.clone()));
    }
    raw_ext(&mut cs, "", &c.doc_comment, None, None);
    cs.ext
        .insert("kind".into(), Value::String(c.kind.as_str().into()));
    for (k, v) in [("abstract", c.is_abstract), ("final", c.is_final)] {
        if v {
            cs.ext.insert(k.into(), Value::Bool(true));
        }
    }
    cs.type_params = template_params(ctx, cdoc.doc.as_ref(), ns);
    cs
}
