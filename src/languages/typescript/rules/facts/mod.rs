//! The facts that only the TypeScript rules read: the group of a kind, the path a member is
//! matched by, the public members of a snapshot, the pairing of members by path, and the
//! assignability of declared type text. Everything else comes from the shared rules core.

pub(crate) mod change;
pub(crate) mod group;
pub(crate) mod member;
pub(crate) mod pair;
pub(crate) mod side;
pub(crate) mod type_text;
