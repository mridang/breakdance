//! One symbol record of a graph, with the fields the converter reads.

use super::availability::Availability;
use super::doc::Doc;
use super::ext_info::ExtInfo;
use super::fn_sig::FnSig;
use super::frag::Frag;
use super::generics::Generics;
use super::ident::Ident;
use super::kind_info::KindInfo;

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
