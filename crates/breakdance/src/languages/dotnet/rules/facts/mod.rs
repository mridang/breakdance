//! The facts that only the .NET rules read: which symbols are API, how far they reach, how a
//! parameter is passed, and what a change obliges others to provide. Everything else comes from
//! the shared rules core.

pub(crate) mod api;
pub(crate) mod member;
pub(crate) mod param;
pub(crate) mod reach;

/// The text a message prints for a type that the snapshot does not record.
pub(crate) const NONE: &str = "<none>";
