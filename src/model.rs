//! Language-agnostic API snapshot. Every adapter converts its tool's JSON into this.
//!
//! Rules for adapters:
//! - `Symbol::id` must be stable across runs and versions: a qualified path built from names
//!   only (never from tool-internal numeric ids), e.g. `com.acme.Foo#bar(int,String)`.
//! - Types are kept as written (`TypeRef::text`); resolve `origin`/`target` when the input
//!   allows it, otherwise leave `Origin::Unknown`.
//! - Anything with no shared slot goes into `Symbol::ext`, never dropped silently.
//! - Anything the adapter could not map is recorded in `Snapshot::unresolved`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Snapshot {
    pub schema_version: u32,
    pub language: String,
    /// Package, crate, module or assembly name.
    pub package: String,
    pub source: SourceInfo,
    pub symbols: Vec<Symbol>,
    pub unresolved: Vec<Unresolved>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SourceInfo {
    pub tool: String,
    pub tool_version: Option<String>,
    /// Version of the input format, when the tool declares one.
    pub format_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Symbol {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// `id` of the containing symbol, if any.
    pub parent: Option<String>,
    pub visibility: Visibility,
    /// Lowercase modifier words as the language spells them: `static`, `final`, `abstract`,
    /// `readonly`, `async`, `sealed`, `override`, `const`, ...
    pub modifiers: Vec<String>,
    pub type_params: Vec<TypeParam>,
    /// extends / implements / conforms-to / mixes-in.
    pub supertypes: Vec<Supertype>,
    /// Callables only.
    pub signature: Option<Signature>,
    /// Fields, properties, constants, aliases (the aliased type).
    pub ty: Option<TypeRef>,
    /// Constant value or enum value, as source text.
    pub value: Option<String>,
    pub deprecated: Option<Deprecation>,
    /// Marked internal / hidden by the language's own convention (`@internal`, doc(hidden), ...).
    pub internal: bool,
    pub docs: Option<String>,
    pub annotations: Vec<String>,
    /// Where the declaration starts, relative to the project root.
    #[serde(default)]
    pub location: Option<Location>,
    /// Language-specific extras with no shared slot.
    pub ext: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Location {
    /// Path relative to the project root, `/` separated.
    pub file: String,
    /// 1-based line.
    pub line: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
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
pub enum Visibility {
    Public,
    Protected,
    /// Package-private, `internal`, `pub(crate)`, `fileprivate`, ...
    Internal,
    Private,
    /// The tool does not say; the core must decide.
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TypeParam {
    pub name: String,
    pub bounds: Vec<TypeRef>,
    pub variance: Option<String>,
    pub default: Option<TypeRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Supertype {
    /// `extends`, `implements`, `conforms`, `includes`, `uses`, ...
    pub relation: String,
    pub ty: TypeRef,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Signature {
    pub params: Vec<Param>,
    pub returns: Option<TypeRef>,
    pub throws: Vec<TypeRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Param {
    pub name: String,
    pub kind: ParamKind,
    pub ty: Option<TypeRef>,
    pub optional: bool,
    pub default: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ParamKind {
    Positional,
    PositionalOnly,
    KeywordOnly,
    /// `*args`, `...rest`, `params`, varargs.
    Variadic,
    /// `**kwargs`.
    KeywordVariadic,
    Block,
    ByRef,
    Out,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TypeRef {
    /// The type as written, normalised only for whitespace.
    pub text: String,
    pub origin: Origin,
    /// `id` of the resolved symbol when known.
    pub target: Option<String>,
    pub args: Vec<TypeRef>,
    pub nullable: Option<bool>,
}

impl TypeRef {
    pub fn text(text: impl Into<String>) -> Self {
        TypeRef {
            text: text.into(),
            origin: Origin::Unknown,
            target: None,
            args: vec![],
            nullable: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// Declared inside the analysed package.
    Internal,
    /// Declared in a dependency.
    External,
    /// Language builtin / standard library.
    Builtin,
    /// A generic type parameter in scope (`T`), not a real type.
    TypeParam,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Deprecation {
    pub message: Option<String>,
    pub since: Option<String>,
    pub for_removal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Unresolved {
    pub symbol: Option<String>,
    pub reason: String,
}

impl Symbol {
    /// Minimal constructor; adapters fill the rest.
    pub fn new(id: impl Into<String>, kind: Kind, name: impl Into<String>) -> Self {
        Symbol {
            id: id.into(),
            kind,
            name: name.into(),
            parent: None,
            visibility: Visibility::Unknown,
            modifiers: vec![],
            type_params: vec![],
            supertypes: vec![],
            signature: None,
            ty: None,
            value: None,
            deprecated: None,
            internal: false,
            docs: None,
            annotations: vec![],
            location: None,
            ext: BTreeMap::new(),
        }
    }
}
