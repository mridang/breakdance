//! Converts one member record of a class into a symbol: a method, a constructor, a field or a
//! constant, an enum constant or a record component.

use super::context::Ctx;
use super::deprecation::deprecation;
use super::ext::Ext;
use super::field::field_symbol;
use super::method::method_symbol;
use super::modifiers::{has_nullable, is_internal, split_vis};
use crate::languages::java::dump::{JMember, MemberKind};
use crate::model::Symbol;

/// Converts one member: a method, a constructor, a field, an enum constant or a record component.
pub(crate) fn adapt_member(
    m: &JMember,
    parent: &str,
    cx: &mut Ctx,
    ordinal: Option<usize>,
) -> Symbol {
    let (vis, mods) = split_vis(&m.modifiers);
    let outer_vars = cx.vars.clone();
    cx.vars
        .extend(m.type_parameters.iter().map(|p| p.name.clone()));
    let nul = has_nullable(&m.annotations);
    let mut s = match m.kind {
        MemberKind::Method | MemberKind::Constructor => method_symbol(m, parent, cx, nul),
        MemberKind::Field | MemberKind::EnumConstant | MemberKind::RecordComponent => {
            field_symbol(m, parent, cx, &mods, ordinal, nul)
        }
    };
    cx.vars = outer_vars;
    s.parent = Some(parent.to_string());
    Ext::of_member(m).apply(&mut s);
    s.visibility = vis;
    s.modifiers = mods;
    s.deprecated = deprecation(m.deprecated, &m.annotations, &m.doc);
    s.internal = is_internal(&m.annotations, &m.doc);
    s.docs = m.doc.clone();
    s.annotations = m.annotations.clone();
    s
}
