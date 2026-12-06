mod members;
mod modifiers;
mod symbol;

pub use members::*;
pub use modifiers::*;
pub use symbol::*;

use sea_query::Iden;

/// Index names.
#[derive(Iden, Clone, Copy)]
pub(super) enum Idx {
    #[iden = "ir_symbol_snapshot_qualified_name"]
    SymbolQualifiedName,
    #[iden = "ir_symbol_snapshot_visibility"]
    SymbolVisibility,
    #[iden = "ir_symbol_parent"]
    SymbolParent,
    #[iden = "ir_type_target"]
    TypeTarget,
    #[iden = "ir_attribute_symbol"]
    AttributeSymbol,
    #[iden = "ir_type_param_symbol"]
    TypeParamSymbol,
}

/// Every column of `ir_symbol`, in the order `SymbolRow::from_row` reads them by name.
pub const SYMBOL_COLUMNS: [IrSymbol; 21] = [
    IrSymbol::Id,
    IrSymbol::SnapshotId,
    IrSymbol::Kind,
    IrSymbol::SourceKind,
    IrSymbol::Visibility,
    IrSymbol::SourceVisibility,
    IrSymbol::VisibilityBasis,
    IrSymbol::ParentId,
    IrSymbol::ParentName,
    IrSymbol::Name,
    IrSymbol::QualifiedName,
    IrSymbol::File,
    IrSymbol::Line,
    IrSymbol::TypeId,
    IrSymbol::Value,
    IrSymbol::Docs,
    IrSymbol::Internal,
    IrSymbol::Deprecated,
    IrSymbol::DeprecationMessage,
    IrSymbol::DeprecationSince,
    IrSymbol::DeprecationForRemoval,
];
