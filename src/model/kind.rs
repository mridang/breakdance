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
