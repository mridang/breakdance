//! One symbol record of a symbol graph and the small shapes it nests: the kind, the identifier,
//! the declaration fragments and the doc comment.

use super::signature::{ExtInfo, FnSig, Generics};
use serde::Deserialize;
use serde_json::Value;

/// One token of a declaration, as the tool splits it.
#[derive(Deserialize, Default, Clone)]
pub(crate) struct Frag {
    /// The token class: `keyword`, `identifier`, `typeIdentifier`, `attribute`, `text`, ...
    #[serde(default)]
    pub(crate) kind: String,
    /// The text of the token exactly as written.
    #[serde(default)]
    pub(crate) spelling: String,
    /// The precise USR a type token refers to, when the tool resolved one.
    #[serde(default, rename = "preciseIdentifier")]
    pub(crate) precise: Option<String>,
}

/// One symbol of a graph, with the fields the adapter reads and the record as written.
#[derive(Deserialize, Clone)]
pub(crate) struct Sym {
    /// The symbol kind, such as `swift.method`.
    pub(crate) kind: KindInfo,
    /// The unique symbol reference.
    pub(crate) identifier: Ident,
    /// The qualified name, one component per entry.
    #[serde(default, rename = "pathComponents")]
    pub(crate) path: Vec<String>,
    /// The declaration as tokens.
    #[serde(default, rename = "declarationFragments")]
    pub(crate) decl: Vec<Frag>,
    /// The access level written in the source.
    #[serde(default, rename = "accessLevel")]
    pub(crate) access: String,
    /// The doc comment, when the symbol has one.
    #[serde(default, rename = "docComment")]
    pub(crate) doc: Option<Doc>,
    /// The function signature, for callables.
    #[serde(default, rename = "functionSignature")]
    pub(crate) sig: Option<FnSig>,
    /// The generic parameters and constraints the symbol declares.
    #[serde(default, rename = "swiftGenerics")]
    pub(crate) generics: Option<Generics>,
    /// The availability entries, as written.
    #[serde(default)]
    pub(crate) availability: Vec<Value>,
    /// The extension record, for members of an extension.
    #[serde(default, rename = "swiftExtension")]
    pub(crate) ext_info: Option<ExtInfo>,
    /// Whether the symbol is part of a special-purpose interface.
    #[serde(default)]
    pub(crate) spi: Option<bool>,
    /// Generic parameters of the enclosing types (not this symbol's own), filled in after
    /// the graphs are read from the `memberOf` relationships.
    #[serde(skip)]
    pub(crate) outer_tparams: Vec<String>,
    /// The symbol exactly as the tool wrote it (kept in `ext["swift_symbol"]`).
    #[serde(skip)]
    pub(crate) raw: Value,
}

/// The kind of a symbol.
#[derive(Deserialize, Clone)]
pub(crate) struct KindInfo {
    /// The kind identifier, such as `swift.struct`.
    pub(crate) identifier: String,
}

/// The unique reference of a symbol.
#[derive(Deserialize, Clone)]
pub(crate) struct Ident {
    /// The USR that identifies the symbol across the graphs.
    pub(crate) precise: String,
}

/// The doc comment of a symbol.
#[derive(Deserialize, Clone)]
pub(crate) struct Doc {
    /// The lines of the comment.
    #[serde(default)]
    pub(crate) lines: Vec<DocLine>,
}

/// One line of a doc comment.
#[derive(Deserialize, Clone)]
pub(crate) struct DocLine {
    /// The text of the line.
    #[serde(default)]
    pub(crate) text: String,
}
