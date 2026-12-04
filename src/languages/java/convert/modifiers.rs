//! Visibility, internal marks and nullability read from modifiers and annotations.

use crate::languages::java::dump::Modifier;
use crate::model::Visibility;

/// The visibility the modifiers give, and the modifier words that are not visibility.
pub(crate) fn split_vis(mods: &[Modifier]) -> (Visibility, Vec<String>) {
    let vis = if mods.contains(&Modifier::Public) {
        Visibility::Public
    } else if mods.contains(&Modifier::Protected) {
        Visibility::Protected
    } else if mods.contains(&Modifier::Private) {
        Visibility::Private
    } else {
        Visibility::Internal
    };
    let rest = mods
        .iter()
        .filter(|m| {
            !matches!(
                m,
                Modifier::Public | Modifier::Protected | Modifier::Private
            )
        })
        .map(|m| m.word().to_string())
        .collect();
    (vis, rest)
}

pub(crate) fn is_internal(annos: &[String], doc: &Option<String>) -> bool {
    annos.iter().any(|a| {
        let name = a.split('(').next().unwrap_or("");
        name.ends_with(".Internal") || name.ends_with("Internal")
    }) || doc.as_deref().is_some_and(|d| {
        d.lines()
            .any(|l| matches!(l.trim(), "@hidden" | "@internal"))
    })
}

pub(crate) fn has_nullable(annos: &[String]) -> bool {
    annos
        .iter()
        .any(|a| a.split('(').next().unwrap_or("").ends_with("Nullable"))
}
