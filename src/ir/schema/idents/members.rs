use sea_query::Iden;

#[derive(Iden, Clone, Copy)]
pub enum IrSignature {
    Table,
    SymbolId,
    ReturnsTypeId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrParam {
    Table,
    SymbolId,
    Position,
    Name,
    SourceKind,
    ParamKind,
    TypeId,
    Optional,
    DefaultText,
}

#[derive(Iden, Clone, Copy)]
pub enum IrThrows {
    Table,
    SymbolId,
    Position,
    TypeId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrTypeParam {
    Table,
    Id,
    SymbolId,
    Position,
    Name,
    Variance,
    DefaultTypeId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrTypeParamBound {
    Table,
    TypeParamId,
    Position,
    TypeId,
}
