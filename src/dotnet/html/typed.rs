//! A type as it is displayed and as its CLR uid.

/// A C# type reference: the text the page shows and the CLR uid it resolves to.
#[derive(Clone)]
pub(crate) struct Typed {
    pub(crate) text: String,
    pub(crate) uid: String,
}
