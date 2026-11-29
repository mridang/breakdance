use sea_query::Iden;

#[derive(Iden, Clone, Copy)]
pub enum IrModifier {
    Table,
    SymbolId,
    Position,
    Modifier,
    SourceKeyword,
}

#[derive(Iden, Clone, Copy)]
pub enum IrRelation {
    Table,
    SymbolId,
    Position,
    Kind,
    SourceRelation,
    TypeId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrAttribute {
    Table,
    Id,
    SymbolId,
    Key,
    Value,
}

#[derive(Iden, Clone, Copy)]
pub enum IrUnresolved {
    Table,
    Id,
    SnapshotId,
    Symbol,
    Reason,
}
