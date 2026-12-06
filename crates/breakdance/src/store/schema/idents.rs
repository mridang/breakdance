use sea_query::Iden;

#[derive(Iden, Clone, Copy)]
pub enum Revision {
    Table,
    Id,
    Language,
    SourceFormat,
    Tool,
    CreatedAt,
    #[iden = "sha256"]
    Sha256,
    RawBlob,
    InputNames,
    InputLengths,
    Package,
    SchemaVersion,
    ToolVersion,
    FormatVersion,
}

#[derive(Iden, Clone, Copy)]
pub enum Symbol {
    Table,
    RevisionId,
    Position,
    Id,
    Kind,
    Visibility,
    Name,
    Parent,
    Internal,
    Docs,
    Value,
    HasSignature,
    Deprecated,
    DeprecatedMessage,
    DeprecatedSince,
    DeprecatedForRemoval,
    ExtraJson,
    /// Position of the symbol's file in `source_file`, or null when it has no location.
    FilePos,
    /// The 1-based line the declaration starts on, or null when unknown.
    Line,
}

/// The distinct files the symbols of one revision are declared in, each path stored once.
#[derive(Iden, Clone, Copy)]
pub enum SourceFile {
    Table,
    RevisionId,
    Position,
    Path,
}

#[derive(Iden, Clone, Copy)]
pub enum TypeRef {
    Table,
    RevisionId,
    RefId,
    SymbolPos,
    Owner,
    Role,
    Slot,
    Position,
    ParentRef,
    Label,
    Text,
    Origin,
    Target,
    Nullable,
    ExtraJson,
}

#[derive(Iden, Clone, Copy)]
pub enum Param {
    Table,
    RevisionId,
    SymbolPos,
    Owner,
    Position,
    Name,
    Kind,
    Optional,
    DefaultValue,
}

#[derive(Iden, Clone, Copy)]
pub enum TypeParam {
    Table,
    RevisionId,
    SymbolPos,
    Owner,
    Position,
    Name,
    Variance,
}
