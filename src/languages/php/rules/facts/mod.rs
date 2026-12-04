//! The facts the PHP rules read: one symbol with its signature, one snapshot of symbols, the pair
//! of snapshots a rule compares and the change one symbol makes between them.

pub(crate) mod addition;
pub(crate) mod attribute;
pub(crate) mod change;
pub(crate) mod comparison;
pub(crate) mod hit;
pub(crate) mod param;
pub(crate) mod signature;
pub(crate) mod snapshot;
pub(crate) mod symbol;
