//! The shared core of the declarative rules. A rule states its spec and what it compares; the core
//! loads both snapshots from the IR tables, pairs their symbols, and turns hits into findings.

pub(crate) mod change;
pub(crate) mod compare;
pub(crate) mod field;
pub(crate) mod hit;
mod inherited;
pub(crate) mod key;
pub(crate) mod param;
pub(crate) mod public_api;
pub mod query;
mod rename;
pub(crate) mod shape;
pub(crate) mod side;
pub(crate) mod spec;
pub(crate) mod symbol;
pub(crate) mod throws;
pub(crate) mod type_param;
pub(crate) mod unexplained;

pub(crate) use change::Change;
pub(crate) use compare::Compare;
pub(crate) use hit::Hit;
pub(crate) use spec::RuleSpec;
