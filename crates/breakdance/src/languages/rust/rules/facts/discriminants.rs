//! Whether an enum's discriminants are defined, read from one snapshot. An enum's discriminants
//! are defined while it is fieldless and has no `Drop` impl, and no variant is non-exhaustive, so
//! `as` casts to its integer value stay allowed.

use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;

/// The facts of one enum in one snapshot: the variants it declares, and the impls it has.
pub struct Discriminants<'a> {
    side: &'a Side,
    symbol: &'a Symbol,
}

impl<'a> Discriminants<'a> {
    /// The facts of the enum `symbol` as the snapshot `side` declares it.
    pub fn of(side: &'a Side, symbol: &'a Symbol) -> Self {
        Self { side, symbol }
    }

    /// The variants the enum declares, in the snapshot's order.
    fn variants(&self) -> Vec<&'a Symbol> {
        let parent = Some(self.symbol.qualified());
        self.side
            .symbols()
            .iter()
            .filter(|s| s.source_kind() == "enum_case" && s.parent() == parent)
            .collect()
    }

    /// Whether the variant has a field, tuple or named, which makes it non-unit.
    fn has_fields(&self, variant: &Symbol) -> bool {
        let parent = Some(variant.qualified());
        self.side
            .symbols()
            .iter()
            .any(|s| s.source_kind() == "field" && s.parent() == parent)
    }

    /// Whether the enum implements `Drop`, by the last segment of the written trait path.
    fn drops(&self) -> bool {
        self.symbol
            .shape()
            .related("implements")
            .iter()
            .any(|t| t.rsplit("::").next() == Some("Drop"))
    }

    /// The causes that leave the enum's discriminants undefined, each in the words a finding
    /// names them with. Empty while the discriminants are defined.
    pub fn causes(&self) -> Vec<&'static str> {
        let variants = self.variants();
        let fields = variants.iter().any(|v| self.has_fields(v));
        let hidden = variants.iter().any(|v| v.has_modifier("non_exhaustive"));
        [
            (self.drops(), "an impl of Drop"),
            (fields, "a variant with fields"),
            (hidden, "a non_exhaustive variant"),
        ]
        .into_iter()
        .filter(|(present, _)| *present)
        .map(|(_, cause)| cause)
        .collect()
    }

    /// Whether the enum's discriminants are defined in this snapshot.
    pub fn defined(&self) -> bool {
        self.causes().is_empty()
    }

    /// The discriminants the enum records, as `Variant = value` pairs in declaration order. Empty
    /// when no variant records a value, which is how an enum with implicit discriminants looks.
    pub fn values(&self) -> String {
        self.variants()
            .iter()
            .filter_map(|variant| {
                variant
                    .value()
                    .map(|value| format!("{} = {value}", variant.name()))
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[cfg(test)]
#[path = "discriminants.test.rs"]
mod tests;
