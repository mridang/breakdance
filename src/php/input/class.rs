//! One class-like entry: a class, interface, trait or enum, with its members.

use super::{ClassConst, ClassKind, Method, Prop};

/// One class-like entry: a class, interface, trait or enum.
pub(crate) struct Class {
    pub(crate) name: String,
    pub(crate) kind: ClassKind,
    pub(crate) is_abstract: bool,
    pub(crate) is_final: bool,
    pub(crate) file: Option<String>,
    pub(crate) doc_comment: Option<String>,
    pub(crate) constants: Vec<ClassConst>,
    pub(crate) properties: Vec<Prop>,
    pub(crate) methods: Vec<Method>,
}
