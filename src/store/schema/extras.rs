use sea_query::Iden;

#[derive(Iden, Clone, Copy)]
pub enum SymbolWord {
    Table,
    RevisionId,
    SymbolPos,
    Owner,
    Kind,
    Position,
    Text,
}

#[derive(Iden, Clone, Copy)]
pub enum Unresolved {
    Table,
    RevisionId,
    Position,
    Symbol,
    Reason,
}

#[derive(Iden, Clone, Copy)]
pub enum SnapshotExtra {
    Table,
    RevisionId,
    Key,
    Value,
}
