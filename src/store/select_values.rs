use super::schema;
use super::schema::{SnapshotExtra, SymbolWord};
use sea_query::{Expr, ExprTrait, Query, SelectStatement, UnionType};

/// Every text column of a revision, one distinct-union of single-column selects.
pub(super) fn sel_values(rev: i64) -> SelectStatement {
    use schema::{Revision as R, Symbol as S, TypeParam as P, TypeRef as T};
    fn col<
        Tb: sea_query::Iden + 'static,
        K: sea_query::Iden + 'static,
        C: sea_query::Iden + 'static,
    >(
        table: Tb,
        key: K,
        column: C,
        rev: i64,
    ) -> SelectStatement {
        Query::select()
            .column(column)
            .from(table)
            .and_where(Expr::col(key).eq(rev))
            .to_owned()
    }
    let mut parts = vec![
        col(S::Table, S::RevisionId, S::Id, rev),
        col(S::Table, S::RevisionId, S::Name, rev),
        col(S::Table, S::RevisionId, S::Parent, rev),
        col(S::Table, S::RevisionId, S::Docs, rev),
        col(S::Table, S::RevisionId, S::Value, rev),
        col(S::Table, S::RevisionId, S::DeprecatedMessage, rev),
        col(S::Table, S::RevisionId, S::DeprecatedSince, rev),
        col(S::Table, S::RevisionId, S::ExtraJson, rev),
        col(T::Table, T::RevisionId, T::Text, rev),
        col(T::Table, T::RevisionId, T::Target, rev),
        col(T::Table, T::RevisionId, T::Label, rev),
        col(
            schema::Param::Table,
            schema::Param::RevisionId,
            schema::Param::Name,
            rev,
        ),
        col(
            schema::Param::Table,
            schema::Param::RevisionId,
            schema::Param::DefaultValue,
            rev,
        ),
        col(P::Table, P::RevisionId, P::Name, rev),
        col(P::Table, P::RevisionId, P::Variance, rev),
        col(
            SymbolWord::Table,
            SymbolWord::RevisionId,
            SymbolWord::Text,
            rev,
        ),
        col(
            schema::Unresolved::Table,
            schema::Unresolved::RevisionId,
            schema::Unresolved::Symbol,
            rev,
        ),
        col(
            schema::Unresolved::Table,
            schema::Unresolved::RevisionId,
            schema::Unresolved::Reason,
            rev,
        ),
        col(
            SnapshotExtra::Table,
            SnapshotExtra::RevisionId,
            SnapshotExtra::Value,
            rev,
        ),
        col(R::Table, R::Id, R::Package, rev),
        col(R::Table, R::Id, R::Tool, rev),
        col(R::Table, R::Id, R::ToolVersion, rev),
        col(R::Table, R::Id, R::FormatVersion, rev),
    ]
    .into_iter();
    let mut first = parts.next().expect("at least one column");
    for part in parts {
        first.union(UnionType::Distinct, part);
    }
    first
}
