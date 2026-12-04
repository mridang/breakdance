//! The section an `h5` heading opens, which decides what the next `pre` or `table` holds.

use crate::base::html::has_class;
use scraper::ElementRef;

/// The kind of content the last `h5` heading announced.
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum Pending {
    #[default]
    Nothing,
    Decl,
    Syntax,
    TypeParams,
    Other,
}

impl Pending {
    /// What the `h5` heading opens: a declaration, the type's syntax, or type parameters.
    pub(crate) fn of(h5: ElementRef<'_>) -> Self {
        if has_class(&h5, "declaration") {
            Self::Decl
        } else if h5
            .value()
            .attr("id")
            .is_some_and(|i| i.ends_with("_syntax"))
        {
            Self::Syntax
        } else if has_class(&h5, "typeParameters") {
            Self::TypeParams
        } else {
            Self::Other
        }
    }
}
