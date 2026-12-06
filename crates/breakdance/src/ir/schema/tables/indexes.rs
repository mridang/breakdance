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
        // `type_params_of` runs once per symbol when a snapshot is read back, and returns the
        // parameters in position order: the symbol leads, and the position makes the order free.
        index(
            Idx::TypeParamSymbol,
            IrTypeParam::Table,
            &[
                &|i| {
                    i.col(IrTypeParam::SymbolId);
                },
                &|i| {
                    i.col(IrTypeParam::Position);
                },
            ],
        ),
    ]
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "indexes.test.rs"]
mod tests;
