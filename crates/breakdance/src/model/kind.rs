//! The declaration kinds and visibility levels a symbol can take.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
/// The declaration kinds a symbol can take, as the snapshot names them.
pub enum Kind {
    Package,
    Class,
    Interface,
    Trait,
    Struct,
    Enum,
    EnumCase,
    Union,
    Protocol,
    Mixin,
    Extension,
    TypeAlias,
    Function,
    Method,
    Constructor,
    Property,
    Field,
    Constant,
    Variable,
    Event,
    Macro,
    Annotation,
    Other,
}

impl Kind {
    /// Every kind, so a check can cover them all.
    pub const ALL: [Kind; 23] = [
        Kind::Package,
        Kind::Class,
        Kind::Interface,
        Kind::Trait,
        Kind::Struct,
        Kind::Enum,
        Kind::EnumCase,
        Kind::Union,
        Kind::Protocol,
        Kind::Mixin,
        Kind::Extension,
        Kind::TypeAlias,
        Kind::Function,
        Kind::Method,
        Kind::Constructor,
        Kind::Property,
        Kind::Field,
        Kind::Constant,
        Kind::Variable,
        Kind::Event,
        Kind::Macro,
        Kind::Annotation,
        Kind::Other,
    ];
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
/// The visibility level a symbol declares.
pub enum Visibility {
    Public,
    Protected,
    /// Package-private, `internal`, `pub(crate)`, `fileprivate`, ...
    Internal,
    Private,
    /// The tool does not say; the core must decide.
    Unknown,
}
