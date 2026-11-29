use super::schema;
use sea_query::{Expr, ExprTrait, Order, Query, SelectStatement};

pub(super) fn for_revision<C: sea_query::Iden + 'static>(
    mut select: SelectStatement,
    col: C,
    revision: i64,
) -> SelectStatement {
    select.and_where(Expr::col(col).eq(revision));
    select
}

pub(super) fn sel_symbols(rev: i64) -> SelectStatement {
    use schema::Symbol as T;
    let mut q = Query::select();
    q.columns([
        T::Id,
        T::Kind,
        T::Visibility,
        T::Name,
        T::Parent,
        T::Internal,
        T::Docs,
        T::Value,
        T::HasSignature,
        T::Deprecated,
        T::DeprecatedMessage,
        T::DeprecatedSince,
        T::DeprecatedForRemoval,
        T::ExtraJson,
    ])
    .from(T::Table)
    .order_by(T::Position, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}

pub(super) fn sel_type_refs(rev: i64) -> SelectStatement {
    use schema::TypeRef as T;
    let mut q = Query::select();
    q.columns([
        T::RefId,
        T::SymbolPos,
        T::Role,
        T::Slot,
        T::Position,
        T::ParentRef,
        T::Label,
        T::Text,
        T::Origin,
        T::Target,
        T::Nullable,
    ])
    .from(T::Table)
    .order_by(T::RefId, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}

pub(super) fn sel_params(rev: i64) -> SelectStatement {
    use schema::Param as T;
    let mut q = Query::select();
    q.columns([T::SymbolPos, T::Name, T::Kind, T::Optional, T::DefaultValue])
        .from(T::Table)
        .order_by(T::SymbolPos, Order::Asc)
        .order_by(T::Position, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}

pub(super) fn sel_type_params(rev: i64) -> SelectStatement {
    use schema::TypeParam as T;
    let mut q = Query::select();
    q.columns([T::SymbolPos, T::Name, T::Variance])
        .from(T::Table)
        .order_by(T::SymbolPos, Order::Asc)
        .order_by(T::Position, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}

pub(super) fn sel_words(rev: i64) -> SelectStatement {
    use schema::SymbolWord as T;
    let mut q = Query::select();
    q.columns([T::SymbolPos, T::Kind, T::Text])
        .from(T::Table)
        .order_by(T::SymbolPos, Order::Asc)
        .order_by(T::Kind, Order::Asc)
        .order_by(T::Position, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}
