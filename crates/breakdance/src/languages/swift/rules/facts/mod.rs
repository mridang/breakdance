//! The facts that only the Swift rules read: what a Swift modifier means, how a parameter is
//! passed and matched, and which change of kind, type or raw value counts. Everything else comes
//! from the shared rules core, which pairs the public API of the two snapshots by qualified name.

pub(crate) mod api;
pub(crate) mod member;
pub(crate) mod pair;
pub(crate) mod param;
pub(crate) mod spelling;
pub(crate) mod types;
