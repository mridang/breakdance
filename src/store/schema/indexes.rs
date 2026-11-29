use super::extras::*;
use super::helpers::*;
use super::idents::*;
use sea_query::IndexCreateStatement;

pub(super) fn index_statements() -> Vec<IndexCreateStatement> {
    vec![
        index(
            Idx::RevisionSha,
            Revision::Table,
            &[&|i| {
                i.col(Revision::Sha256);
            }],
        ),
        index(
            Idx::SymbolId,
            Symbol::Table,
            &[&|i| {
                i.col(Symbol::RevisionId).col(Symbol::Id);
            }],
        ),
        index(
            Idx::SymbolParent,
            Symbol::Table,
            &[&|i| {
                i.col(Symbol::RevisionId).col(Symbol::Parent);
            }],
        ),
        index(
            Idx::TypeRefOwner,
            TypeRef::Table,
            &[&|i| {
                i.col(TypeRef::RevisionId)
                    .col(TypeRef::Owner)
                    .col(TypeRef::Role);
            }],
        ),
        index(
            Idx::TypeRefParent,
            TypeRef::Table,
            &[&|i| {
                i.col(TypeRef::RevisionId).col(TypeRef::ParentRef);
            }],
        ),
        index(
            Idx::TypeRefTarget,
            TypeRef::Table,
            &[&|i| {
                i.col(TypeRef::RevisionId).col(TypeRef::Target);
            }],
        ),
        index(
            Idx::TypeRefSymbol,
            TypeRef::Table,
            &[&|i| {
                i.col(TypeRef::RevisionId).col(TypeRef::SymbolPos);
            }],
        ),
        index(
            Idx::ParamOwner,
            Param::Table,
            &[&|i| {
                i.col(Param::RevisionId).col(Param::Owner);
            }],
        ),
        index(
            Idx::TypeParamOwner,
            TypeParam::Table,
            &[&|i| {
                i.col(TypeParam::RevisionId).col(TypeParam::Owner);
            }],
        ),
        index(
            Idx::SymbolWordOwner,
            SymbolWord::Table,
            &[&|i| {
                i.col(SymbolWord::RevisionId).col(SymbolWord::Owner);
            }],
        ),
        index(
            Idx::UnresolvedSymbol,
            Unresolved::Table,
            &[&|i| {
                i.col(Unresolved::RevisionId).col(Unresolved::Symbol);
            }],
        ),
    ]
}
