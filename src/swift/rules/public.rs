//! The facts of one public symbol that the Swift rules compare.

use std::collections::{BTreeMap, BTreeSet};

/// One public symbol with the facts the Swift rules compare.
#[derive(Debug, Clone)]
pub(super) struct Public {
    /// The qualified name, which identifies the symbol across the two snapshots.
    pub(super) qualified_name: String,
    /// The IR kind word, or the source kind when the kind is outside the vocabulary.
    pub(super) kind: String,
    /// The qualified name of the enclosing symbol, when there is one.
    pub(super) parent: Option<String>,
    /// The source file the symbol is declared in.
    pub(super) file: Option<String>,
    /// The line the symbol is declared on.
    pub(super) line: Option<i64>,
    /// Written type of a symbol with no signature (a property, alias or constant). `None` when the
    /// symbol has a signature or neither a type nor a value.
    pub(super) attr: Option<String>,
    /// Return type as written, when the signature names one.
    pub(super) returns: Option<String>,
    /// The parameters of the signature, in position order.
    pub(super) params: Vec<PublicParam>,
    /// Type text of each supertype (conformance, extension, ...).
    pub(super) supertypes: Vec<String>,
    /// Modifier keywords as written: `final`, `static`, `class`, `let`, `open`, ...
    pub(super) modifiers: BTreeSet<String>,
    /// Raw value of an enum case, as source text.
    pub(super) value: Option<String>,
    /// Each type parameter by name, with the text of every bound it has.
    pub(super) type_params: BTreeMap<String, BTreeSet<String>>,
}

/// One parameter of a public callable, as the rules compare it.
#[derive(Debug, Clone)]
pub(super) struct PublicParam {
    /// The zero-based position of the parameter in the signature.
    pub(super) position: i64,
    /// The internal name of the parameter.
    pub(super) name: String,
    /// The written type text, empty when the type is unknown.
    pub(super) ty: String,
    /// Whether the parameter has a default, so callers may omit it.
    pub(super) optional: bool,
    /// The parameter kind word the IR stores: `keyword_only`, `by_ref`, `variadic`, ...
    pub(super) source_kind: String,
    /// The default expression, when the parameter has one.
    pub(super) default: Option<String>,
}
