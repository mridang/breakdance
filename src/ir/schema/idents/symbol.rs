use sea_query::Iden;

#[derive(Iden, Clone, Copy)]
pub enum IrSnapshot {
    Table,
    Id,
    Language,
    Package,
    Tool,
    ToolVersion,
    FormatVersion,
    SchemaVersion,
}

#[derive(Iden, Clone, Copy)]
pub enum IrSymbol {
    Table,
    Id,
    SnapshotId,
    Kind,
    SourceKind,
    Visibility,
    SourceVisibility,
    VisibilityBasis,
    ParentId,
    ParentName,
    Name,
    QualifiedName,
    File,
    Line,
    TypeId,
    Value,
    Docs,
    Internal,
    Deprecated,
    DeprecationMessage,
    DeprecationSince,
    DeprecationForRemoval,
}

#[derive(Iden, Clone, Copy)]
pub enum IrType {
    Table,
    Id,
    Text,
    Origin,
    TargetName,
    TargetId,
    Nullable,
}

#[derive(Iden, Clone, Copy)]
pub enum IrTypeArg {
    Table,
    TypeId,
    Position,
    ArgId,
}
