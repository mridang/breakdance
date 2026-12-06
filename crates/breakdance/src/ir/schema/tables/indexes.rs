use crate::ir::schema::helpers::*;
use crate::ir::schema::idents::*;
use sea_query::IndexCreateStatement;

pub(super) fn index_statements() -> Vec<IndexCreateStatement> {
    vec![
        index(
            Idx::SymbolQualifiedName,
            IrSymbol::Table,
            &[
                &|i| {
                    i.col(IrSymbol::SnapshotId);
                },
                &|i| {
                    i.col(IrSymbol::QualifiedName);
                },
            ],
        ),
        index(
            Idx::SymbolVisibility,
            IrSymbol::Table,
            &[
                &|i| {
                    i.col(IrSymbol::SnapshotId);
                },
                &|i| {
                    i.col(IrSymbol::Visibility);
                },
            ],
        ),
        index(
            Idx::SymbolParent,
            IrSymbol::Table,
            &[&|i| {
                i.col(IrSymbol::ParentId);
            }],
        ),
        index(
            Idx::TypeTarget,
            IrType::Table,
            &[&|i| {
                i.col(IrType::TargetId);
            }],
        ),
        index(
            Idx::AttributeSymbol,
            IrAttribute::Table,
            &[&|i| {
                i.col(IrAttribute::SymbolId);
            }],
        ),
    ]
}
