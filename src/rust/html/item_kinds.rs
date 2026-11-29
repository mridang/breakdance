//! Rustdoc HTML conversion of ITEM_KINDS, sel, ws, has_class and others.

use scraper::{ElementRef, Selector};

/// Body classes of rustdoc's item pages.
pub(crate) const ITEM_KINDS: &[&str] = &[
    "struct",
    "enum",
    "union",
    "trait",
    "traitalias",
    "fn",
    "type",
    "constant",
    "static",
    "macro",
    "derive",
    "attr",
];
/// Kind words rustdoc puts in the `title` of a link to an item.
pub(crate) const LINK_KINDS: &[&str] = &[
    "struct",
    "enum",
    "union",
    "trait",
    "traitalias",
    "fn",
    "type",
    "constant",
    "static",
    "macro",
    "derive",
    "attr",
    "mod",
    "primitive",
];
pub(crate) const PRIMITIVES: &[&str] = &[
    "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16",
    "u32", "u64", "u128", "usize", "never",
];
pub(crate) const STD_CRATES: &[&str] = &["std", "core", "alloc", "proc_macro", "test"];
/// What the rendered HTML cannot give. Recorded on the crate root as `ext["html_gaps"]`.
pub(crate) const GAPS: &[&str] = &[
    "doc(hidden) items are not rendered",
    "derives appear as plain trait implementations with no derive marker",
    "trait implementations of a local trait for foreign types are only in the trait's JavaScript data",
    "cfg features appear only as the rendered portability note (ext portability)",
    "`pub use x as _` re-exports are not rendered",
];

pub(crate) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

pub(crate) fn ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn has_class(e: &ElementRef, class: &str) -> bool {
    e.value()
        .attr("class")
        .is_some_and(|v| v.split_whitespace().any(|x| x == class))
}

pub(crate) fn attr_of(e: &ElementRef, name: &str) -> String {
    e.value().attr(name).unwrap_or("").to_string()
}

pub(crate) fn keep(_: &ElementRef) -> bool {
    false
}

pub(crate) fn skip_where(e: &ElementRef) -> bool {
    has_class(e, "where")
}
