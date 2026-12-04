//! The supertypes a declaration page lists, by the part each plays in the declaration.

/// The superclass, implemented types, mixins and `on` constraints of a declaration.
#[derive(Default)]
pub(crate) struct Supertypes {
    pub(crate) extends: Option<String>,
    pub(crate) implements: Vec<String>,
    pub(crate) mixins: Vec<String>,
    pub(crate) on: Vec<String>,
}
