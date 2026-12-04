//! The facts that only the Python rules read: the containers Griffe's diff recurses into and the
//! member pairs it compares by Griffe's kinds, the parameter details, the scope of a method,
//! and the containers whose implementers a new member breaks. Everything else comes from the
//! shared rules core.

mod container;
mod param;
mod py_change;
mod scope;

pub(crate) use container::Container;
pub(crate) use param::ParamChange;
pub(crate) use py_change::{MemberPair, PyChange};
pub(crate) use scope::Scope;
