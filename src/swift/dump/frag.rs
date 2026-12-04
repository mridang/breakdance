//! One token of a declaration, as the tool splits it.

/// One token of a declaration, as the tool splits it.
#[derive(Clone, Default)]
pub(crate) struct Frag {
    /// The token class: `keyword`, `identifier`, `typeIdentifier`, `attribute`, `text`, ...
    pub(crate) kind: String,
    /// The text of the token exactly as written.
    pub(crate) spelling: String,
    /// The precise USR a type token refers to, when the tool resolved one.
    pub(crate) precise: Option<String>,
}
