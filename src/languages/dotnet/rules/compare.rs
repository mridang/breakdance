//! Comparison helpers shared by the rules: pairing old and new symbols, removals and visibility
//! ranks.

use super::hit::Hit;
use super::side::{Member, Side};
use crate::ir::vocab::{SymbolKind, Visibility};

/// Ranks visibility so that a larger number is more visible.
pub(crate) fn rank(v: Visibility) -> u8 {
    match v {
        Visibility::Public => 3,
        Visibility::Protected => 2,
        Visibility::Internal => 1,
        Visibility::Private => 0,
    }
}

/// Members that are API on the old side and present on the new side, by qualified name.
pub(crate) fn common<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Member, &'a Member)> {
    old.values()
        .filter(|o| o.is_api())
        .filter_map(|o| new.get(&o.qualified).map(|n| (o, n)))
        .collect()
}

/// True when the old callable is still on the new side as the same overload with optional
/// parameters added at the end. Its qualified name changes with the parameter list, but every
/// existing call still compiles, so the old overload is not removed.
pub(crate) fn widened_by_optional(old: &Member, new: &Side) -> bool {
    let Some(name) = old.qualified.split('(').next() else {
        return false;
    };
    let count = old.params.len();
    new.values().any(|m| {
        m.qualified.split('(').next() == Some(name)
            && m.params.len() > count
            && m.params[..count]
                .iter()
                .zip(&old.params)
                .all(|(a, b)| a.ty == b.ty && a.kind == b.kind)
            && m.params[count..].iter().all(|p| p.optional)
    })
}

/// Members of the old side that the new side no longer has, when `keep` accepts them.
pub(crate) fn removed(old: &Side, new: &Side, keep: impl Fn(&Member) -> bool) -> Vec<Hit> {
    old.values()
        .filter(|m| keep(m) && !new.contains_key(&m.qualified) && !widened_by_optional(m, new))
        .map(|m| m.hit(Vec::new()))
        .collect()
}

/// Writes an optional type text, or `<none>` when it is missing.
pub(crate) fn text_or_none(text: &Option<String>) -> String {
    text.clone().unwrap_or_else(|| "<none>".to_owned())
}

/// Kinds that a consumer calls and an implementer must provide.
pub(crate) fn is_callable_member(kind: Option<SymbolKind>) -> bool {
    matches!(
        kind,
        Some(SymbolKind::Method | SymbolKind::Property | SymbolKind::Event | SymbolKind::Subscript)
    )
}

/// Reports whether a setter's visibility is part of the API (public, protected or both).
pub(crate) fn api_setter(word: &Option<String>) -> bool {
    matches!(
        word.as_deref(),
        Some("public" | "protected" | "protected internal")
    )
}
