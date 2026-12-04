//! The badges of a member that the page shows beside its name.

/// The badges of a member: static, abstract, const, final and late.
#[derive(Default, Clone, Copy)]
pub(crate) struct Flags {
    pub(crate) is_static: bool,
    pub(crate) is_abstract: bool,
    pub(crate) is_const: bool,
    pub(crate) is_final: bool,
    pub(crate) is_late: bool,
}
