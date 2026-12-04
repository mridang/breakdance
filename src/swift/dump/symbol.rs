//! One symbol record of a graph and the small shapes it nests: the kind, the identifier, the
//! declaration fragments and the doc comment.

use super::availability::Availability;
use super::signature::{ExtInfo, FnSig, Generics};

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

/// One symbol of a graph, with the fields the converter reads.
#[derive(Clone)]
pub(crate) struct Sym {
    /// The symbol kind, such as `swift.method`.
    pub(crate) kind: KindInfo,
    /// The unique symbol reference.
    pub(crate) identifier: Ident,
    /// The qualified name, one component per entry.
    pub(crate) path: Vec<String>,
    /// The declaration as tokens.
    pub(crate) decl: Vec<Frag>,
    /// The access level written in the source.
    pub(crate) access: String,
    /// The doc comment, when the symbol has one.
    pub(crate) doc: Option<Doc>,
    /// The function signature, for callables.
    pub(crate) sig: Option<FnSig>,
    /// The generic parameters and constraints the symbol declares.
    pub(crate) generics: Option<Generics>,
    /// The availability entries of the symbol.
    pub(crate) availability: Vec<Availability>,
    /// The extension record, for members of an extension.
    pub(crate) ext_info: Option<ExtInfo>,
    /// Whether the symbol is part of a special-purpose interface.
    pub(crate) spi: Option<bool>,
    /// Generic parameters of the enclosing types (not this symbol's own), filled in from the
    /// `memberOf` relationships before conversion.
    pub(crate) outer_tparams: Vec<String>,
}

/// The kind of a symbol.
#[derive(Clone)]
pub(crate) struct KindInfo {
    /// The kind identifier, such as `swift.struct`.
    pub(crate) identifier: String,
}

/// The unique reference of a symbol.
#[derive(Clone)]
pub(crate) struct Ident {
    /// The USR that identifies the symbol across the graphs.
    pub(crate) precise: String,
}

/// The doc comment of a symbol.
#[derive(Clone, Default)]
pub(crate) struct Doc {
    /// The lines of the comment.
    pub(crate) lines: Vec<DocLine>,
}

/// One line of a doc comment.
#[derive(Clone)]
pub(crate) struct DocLine {
    /// The text of the line.
    pub(crate) text: String,
}
