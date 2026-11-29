//! The class-level symbol of one class-like entry: kind, modifiers, supertypes, backing type,
//! template parameters and the raw input fields kept beside them.

use super::base::*;
use super::class_kind::*;
use super::ctx::*;
use super::ext::*;
use super::input::*;
use super::templates::*;
use crate::model::*;
use serde_json::json;

/// Builds the symbol of one class-like entry. A trait the dump lists is recorded as not merged
/// into the class, because the emitter does not merge trait members.
pub(crate) fn class_symbol(
    ctx: &Ctx,
    c: &Class,
    ns: &str,
    unresolved: &mut Vec<Unresolved>,
) -> Symbol {
    let short = c.name.rsplit('\\').next().unwrap_or(&c.name);
    let kind = class_kind(c, unresolved);
    let (mut cs, cdoc) = base_symbol(
        c.name.clone(),
        kind,
        short,
        None,
        &c.doc_comment,
        c.deprecated,
        &c.attributes,
    );
    cs.visibility = Visibility::Public;
    if c.is_abstract && kind == Kind::Class {
        cs.modifiers.push("abstract".into());
    }
    if c.is_final {
        cs.modifiers.push("final".into());
    }
    if c.readonly {
        cs.modifiers.push("readonly".into());
    }
    if let Some(e) = &c.extends {
        cs.supertypes.push(Supertype {
            relation: "extends".into(),
            ty: ctx.type_ref(e, true, ns, Some(false)),
        });
    }
    let rel = if kind == Kind::Interface {
        "extends"
    } else {
        "implements"
    };
    for i in &c.implements {
        cs.supertypes.push(Supertype {
            relation: rel.into(),
            ty: ctx.type_ref(i, true, ns, Some(false)),
        });
    }
    for t in &c.traits {
        cs.supertypes.push(Supertype {
            relation: "uses".into(),
            ty: ctx.type_ref(t, true, ns, Some(false)),
        });
    }
    if let Some(b) = &c.backing_type {
        cs.ty = Some(native_ty(ctx, b, ns));
    }
    if let Some(f) = &c.file {
        cs.ext.insert("file".into(), json!(f));
    }
    raw_ext(&mut cs, "", &c.doc_comment, None, None);
    cs.ext.insert("kind".into(), json!(c.kind));
    if let Some(k) = c.backing_type.as_ref().and_then(|t| t.kind.as_ref()) {
        cs.ext.insert("backingType_kind".into(), json!(k));
    }
    for (k, v) in [
        ("abstract", c.is_abstract),
        ("final", c.is_final),
        ("readonly", c.readonly),
        ("deprecated", c.deprecated),
    ] {
        if v {
            cs.ext.insert(k.into(), json!(true));
        }
    }
    cs.type_params = template_params(ctx, cdoc.doc.as_ref(), ns);
    if !c.traits.is_empty() {
        unresolved.push(Unresolved {
            symbol: Some(c.name.clone()),
            reason: "trait members are not merged into the using class by the tool".into(),
        });
    }
    cs
}
