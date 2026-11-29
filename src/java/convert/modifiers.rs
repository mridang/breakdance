//! Visibility, internal marks and nullability read from modifiers and annotations.

use crate::model::Visibility;

pub(crate) fn split_vis(mods: &[String]) -> (Visibility, Vec<String>) {
    let vis = if mods.iter().any(|m| m == "public") {
        Visibility::Public
    } else if mods.iter().any(|m| m == "protected") {
        Visibility::Protected
    } else if mods.iter().any(|m| m == "private") {
        Visibility::Private
    } else {
        Visibility::Internal
    };
    let rest = mods
        .iter()
        .filter(|m| !matches!(m.as_str(), "public" | "protected" | "private"))
        .cloned()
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
