//! The type that declares a member: its kind and qualified name.

use crate::languages::java::dump::TypeKind;

/// The declaring type of a member, as a member's reader needs it.
#[derive(Clone, Copy)]
pub(crate) struct Owner<'a> {
    pub(crate) kind: TypeKind,
    pub(crate) qualified_name: &'a str,
}
