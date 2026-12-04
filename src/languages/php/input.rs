//! Typed input of the PHP adapter: the classes, their members and the namespace-level functions
//! that the phpDocumentor HTML readers return. `crate::languages::php::convert` turns them into symbols. Only
//! what those pages show is held here, so a field the pages never give does not exist.

mod class;
mod class_const;
mod class_kind;
mod int_expr;
mod literal;
mod method;
mod parameter;
mod prop;
mod ty;

pub(crate) use class::Class;
pub(crate) use class_const::ClassConst;
pub(crate) use class_kind::ClassKind;
pub(crate) use literal::Literal;
pub(crate) use method::Method;
pub(crate) use parameter::Parameter;
pub(crate) use prop::Prop;
pub(crate) use ty::Ty;

/// The class-like entries and the namespace-level functions read from one set of pages.
pub(crate) struct Input {
    pub(crate) classes: Vec<Class>,
    pub(crate) functions: Vec<Method>,
}
