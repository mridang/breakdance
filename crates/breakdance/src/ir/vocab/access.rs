use super::UnknownWord;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

string_enum! {
    /// Access level. A symbol whose level the tool does not say keeps NULL, not a value here.
    pub enum Visibility {
        Public = "public",
        Protected = "protected",
        Internal = "internal",
        Private = "private",
    }
}

string_enum! {
    /// How a language says what a symbol's visibility is.
    pub enum VisibilityBasis {
        /// An access keyword or modifier in the source (`public`, `pub(crate)`, `private`).
        Keyword = "keyword",
        /// A naming convention (capital letter in Go, leading underscore in Python and Dart).
        Naming = "naming",
    }
}
