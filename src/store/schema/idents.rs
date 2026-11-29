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
