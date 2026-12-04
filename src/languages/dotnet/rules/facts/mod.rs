//! The facts the .NET breakage rules read: symbols, their parameters and type parameters, the pairs
//! of old and new symbols, and the hits a rule turns into findings.

pub(crate) mod change;
pub(crate) mod hit;
pub(crate) mod loader;
pub(crate) mod member;
pub(crate) mod pairing;
pub(crate) mod param;
pub(crate) mod reach;
pub(crate) mod side;
pub(crate) mod type_param;
pub(crate) mod type_ref;
