//! Converts one member record of a class into a symbol: a method, a constructor, a field or a
//! constant, an enum constant or a record component.

use super::context::Ctx;
use super::deprecation::deprecation;
use super::field::field_symbol;
use super::method::method_symbol;
use super::modifiers::{has_nullable, is_internal, split_vis};
use crate::java::dump::JMember;
use crate::model::{Symbol, Unresolved};
use serde_json::json;

/// Converts one member, or None (with an unresolved entry) for a member kind the dump does not
/// know.
pub(crate) fn adapt_member(
    m: &JMember,
    parent: &str,
    cx: &mut Ctx,
    ordinal: Option<usize>,
    unresolved: &mut Vec<Unresolved>,
) -> Option<Symbol> {
    let (vis, mods) = split_vis(&m.modifiers);
    let outer_vars = cx.vars.clone();
    cx.vars
        .extend(m.type_parameters.iter().map(|p| p.name.clone()));
    let nul = has_nullable(&m.annotations);
    let built = match m.kind.as_str() {
        "METHOD" | "CONSTRUCTOR" => Some(method_symbol(m, parent, cx, nul)),
        "FIELD" | "ENUM_CONSTANT" | "RECORD_COMPONENT" => {
            Some(field_symbol(m, parent, cx, &mods, ordinal, nul))
        }
        other => {
            unresolved.push(Unresolved {
                symbol: Some(format!("{parent}#{}", m.name)),
                reason: format!("unknown member kind {other}"),
            });
            None
        }
    };
    cx.vars = outer_vars;
    let mut s = built?;
    s.parent = Some(parent.to_string());
    s.ext.insert("kind".into(), json!(m.kind));
    s.ext.insert("modifiers".into(), json!(m.modifiers));
    if let Some(r) = &m.return_type {
        s.ext.insert("returnType".into(), json!(r));
    }
    if m.var_args {
        s.ext.insert("varArgs".into(), json!(true));
    }
    s.visibility = vis;
    s.modifiers = mods;
    s.deprecated = deprecation(m.deprecated, &m.annotations, &m.doc);
    s.internal = is_internal(&m.annotations, &m.doc);
    s.docs = m.doc.clone();
    s.annotations = m.annotations.clone();
    Some(s)
}
