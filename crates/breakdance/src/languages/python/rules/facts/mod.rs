//! The facts that only the Python rules read: the containers Griffe's diff recurses into and the
//! member pairs it compares by Griffe's kinds, the parameter details, the scope of a method,
//! the containers whose implementers a new member breaks, and the reading of annotations and
//! literal values, and the bound of a type variable. Everything else comes from the shared rules core.

mod annotation;
mod container;
mod lineage;
mod literal;
mod param;
mod py_change;
mod scope;
mod type_var;

pub(crate) use annotation::Annotation;
pub(crate) use container::Container;
pub(crate) use lineage::Lineage;
pub(crate) use literal::Literal;
pub(crate) use param::ParamChange;
pub(crate) use py_change::{MemberPair, PyChange};
pub(crate) use scope::Scope;
pub(crate) use type_var::TypeVarText;
