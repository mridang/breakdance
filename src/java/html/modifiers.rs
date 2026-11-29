//! Modifier words for javadoc members and classes: the implicit ones javadoc does not print, and
//! the canonical order.

/// Adds each wanted word that the modifiers do not already have.
pub(crate) fn add_missing(mods: &mut Vec<String>, wanted: &[&str]) {
    for w in wanted {
        if !mods.iter().any(|m| m == w) {
            mods.push(w.to_string());
        }
    }
}

/// Adds the implicit modifiers of a member that javadoc does not print, from its owner.
pub(crate) fn implicit_modifiers(kind: &str, interface: bool, modifiers: &mut Vec<String>) {
    match kind {
        "METHOD" if interface => {
            if !modifiers
                .iter()
                .any(|m| matches!(m.as_str(), "private" | "protected"))
            {
                add_missing(modifiers, &["public"]);
            }
            if !modifiers
                .iter()
                .any(|m| matches!(m.as_str(), "default" | "static" | "private"))
            {
                add_missing(modifiers, &["abstract"]);
            }
        }
        "FIELD" if interface => add_missing(modifiers, &["public", "static", "final"]),
        "ENUM_CONSTANT" => add_missing(modifiers, &["public", "static", "final"]),
        _ => {}
    }
}

/// Adds the implicit modifiers of a class page: an interface or annotation is abstract, a record is
/// final, and a nested type that is not a class is static.
pub(crate) fn class_implicit_modifiers(kind: &str, nested: bool, modifiers: &mut Vec<String>) {
    match kind {
        "INTERFACE" => add_missing(modifiers, &["abstract"]),
        "ANNOTATION_TYPE" => add_missing(modifiers, &["abstract"]),
        "RECORD" => add_missing(modifiers, &["final"]),
        _ => {}
    }
    if nested && kind != "CLASS" {
        add_missing(modifiers, &["static"]);
    }
}

/// The order a javadoc modifier list is printed in, as the JSON dump lists them.
const MODIFIER_ORDER: &[&str] = &[
    "public",
    "protected",
    "private",
    "abstract",
    "default",
    "static",
    "sealed",
    "non-sealed",
    "final",
    "transient",
    "volatile",
    "synchronized",
    "native",
    "strictfp",
];

/// Sorts modifier words into the canonical order and drops duplicates.
pub(crate) fn ordered(mut mods: Vec<String>) -> Vec<String> {
    mods.sort_by_key(|m| {
        MODIFIER_ORDER
            .iter()
            .position(|o| o == m)
            .unwrap_or(usize::MAX)
    });
    mods.dedup();
    mods
}
