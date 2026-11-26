//! Typed schema and statements of the in-memory reachability database: the normalised
//! API-surface tables, the derivations that classify symbols, and the shortest-path walk.
//!
//! Symbol ids are the snapshot's stable ids. `symbol.internal` is the effective flag (snapshot
//! flag, policy markers, language defaults); `symbol.marked` is 1 when the symbol or an ancestor
//! carries a public_api_marker. `node` is a type node: the symbol id when the TypeRef resolves
//! (target), otherwise `ext:<text>`; `node.allowed` is 1 for an external type the policy's
//! allow_external globs accept. `edge.kind` is `mention` (symbol -> type it names directly: ty,
//! params, returns, throws, bounds, supertypes), `arg` (type -> generic argument) or `member`
//! (symbol -> public member). `config.explicit` is 1 when the policy lists public_api_markers.

use crate::store::db;
use rusqlite::Connection;
use sea_query::{
    ColumnDef, CommonTableExpression, Expr, ExprTrait, Func, Iden, Index, JoinType, OnConflict,
    Order, OverStatement, Query, SelectStatement, Table, UnionType, WindowStatement, WithClause,
    WithQuery,
};

#[derive(Iden, Clone, Copy)]
pub enum Symbol {
    Table,
    Id,
    Kind,
    Name,
    Visibility,
    Internal,
    Marked,
    ParentId,
}

#[derive(Iden, Clone, Copy)]
pub enum Node {
    Table,
    Id,
    Text,
    Origin,
    Allowed,
}

#[derive(Iden, Clone, Copy)]
pub enum Edge {
    Table,
    A,
    B,
    Kind,
}

#[derive(Iden, Clone, Copy)]
pub enum BasePublic {
    Table,
    Id,
}

#[derive(Iden, Clone, Copy)]
pub enum ApiSym {
    Table,
    Id,
}

#[derive(Iden, Clone, Copy)]
pub enum HiddenSym {
    Table,
    Id,
}

#[derive(Iden, Clone, Copy)]
pub enum LeakTarget {
    Table,
    NodeId,
    Rule,
}

#[derive(Iden, Clone, Copy)]
pub enum Config {
    Table,
    Explicit,
}

/// The recursive visibility walk.
#[derive(Iden, Clone, Copy)]
enum P {
    Table,
    Id,
}

/// The recursive reachability walk.
#[derive(Iden, Clone, Copy)]
enum Walk {
    Table,
    Seed,
    Node,
    Depth,
    Path,
    Hidden,
}

#[derive(Iden, Clone, Copy)]
enum Ranked {
    Table,
    Seed,
    Node,
    Rule,
    Path,
    Rn,
}

#[derive(Iden, Clone, Copy)]
enum Idx {
    SymbolParent,
    NodeOrigin,
    EdgeB,
}

pub const KIND_MEMBER: &str = "member";
pub const KIND_MENTION: &str = "mention";
pub const KIND_ARG: &str = "arg";
pub const RULE_DEPENDENCY_LEAK: &str = "dependency_leak";
pub const RULE_INTERNAL_LEAK: &str = "internal_leak";
/// Separates node ids in a walk's path (ASCII unit separator).
pub const PATH_SEPARATOR_CODE: i32 = 31;
/// Depth bound of the walk.
pub const MAX_DEPTH: i32 = 12;

fn flag<C: Iden + Copy + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .integer()
        .not_null()
        .check(Expr::col(col).is_in([0, 1]))
        .to_owned()
}

fn text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().not_null().to_owned()
}

fn id_table<T: Iden + 'static, C: Iden + 'static>(
    table: T,
    col: C,
) -> sea_query::TableCreateStatement {
    Table::create()
        .table(table)
        .col(ColumnDef::new(col).text().not_null().primary_key())
        .to_owned()
}

/// Creates the empty tables and indexes.
pub fn create(conn: &Connection) -> rusqlite::Result<()> {
    db::create(
        conn,
        Table::create()
            .table(Symbol::Table)
            .col(ColumnDef::new(Symbol::Id).text().not_null().primary_key())
            .col(text(Symbol::Kind))
            .col(text(Symbol::Name))
            .col(text(Symbol::Visibility))
            .col(flag(Symbol::Internal))
            .col(flag(Symbol::Marked))
            .col(ColumnDef::new(Symbol::ParentId).text()),
    )?;
    db::create(
        conn,
        Index::create()
            .name(Idx::SymbolParent.to_string())
            .table(Symbol::Table)
            .col(Symbol::ParentId),
    )?;
    db::create(
        conn,
        Table::create()
            .table(Node::Table)
            .col(ColumnDef::new(Node::Id).text().not_null().primary_key())
            .col(text(Node::Text))
            .col(text(Node::Origin))
            .col(flag(Node::Allowed)),
    )?;
    db::create(
        conn,
        Index::create()
            .name(Idx::NodeOrigin.to_string())
            .table(Node::Table)
            .col(Node::Origin)
            .col(Node::Allowed),
    )?;
    db::create(
        conn,
        Table::create()
            .table(Edge::Table)
            .col(text(Edge::A))
            .col(text(Edge::B))
            .col(text(Edge::Kind))
            .primary_key(Index::create().col(Edge::A).col(Edge::B).col(Edge::Kind)),
    )?;
    db::create(
        conn,
        Index::create()
            .name(Idx::EdgeB.to_string())
            .table(Edge::Table)
            .col(Edge::B),
    )?;
    db::create(conn, &id_table(BasePublic::Table, BasePublic::Id))?;
    db::create(conn, &id_table(ApiSym::Table, ApiSym::Id))?;
    db::create(conn, &id_table(HiddenSym::Table, HiddenSym::Id))?;
    db::create(
        conn,
        Table::create()
            .table(LeakTarget::Table)
            .col(text(LeakTarget::NodeId))
            .col(text(LeakTarget::Rule))
            .primary_key(
                Index::create()
                    .col(LeakTarget::NodeId)
                    .col(LeakTarget::Rule),
            ),
    )?;
    db::create(
        conn,
        Table::create()
            .table(Config::Table)
            .col(flag(Config::Explicit)),
    )
}

pub fn insert_config(conn: &Connection, explicit: bool) -> rusqlite::Result<usize> {
    db::exec(
        conn,
        Query::insert()
            .into_table(Config::Table)
            .columns([Config::Explicit])
            .values_panic([explicit.into()]),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn insert_symbol(
    conn: &Connection,
    id: &str,
    kind: String,
    name: &str,
    visibility: String,
    internal: bool,
    marked: bool,
    parent: Option<&str>,
) -> rusqlite::Result<usize> {
    db::exec(
        conn,
        Query::insert()
            .into_table(Symbol::Table)
            .columns([
                Symbol::Id,
                Symbol::Kind,
                Symbol::Name,
                Symbol::Visibility,
                Symbol::Internal,
                Symbol::Marked,
                Symbol::ParentId,
            ])
            .values_panic([
                id.into(),
                kind.into(),
                name.into(),
                visibility.into(),
                internal.into(),
                marked.into(),
                parent.map(str::to_string).into(),
            ])
            .on_conflict(OnConflict::new().do_nothing().to_owned()),
    )
}

pub fn insert_node(
    conn: &Connection,
    id: &str,
    text: &str,
    origin: String,
    allowed: bool,
) -> rusqlite::Result<usize> {
    db::exec(
        conn,
        Query::insert()
            .into_table(Node::Table)
            .columns([Node::Id, Node::Text, Node::Origin, Node::Allowed])
            .values_panic([id.into(), text.into(), origin.into(), allowed.into()])
            .on_conflict(OnConflict::new().do_nothing().to_owned()),
    )
}

pub fn insert_edge(conn: &Connection, a: &str, b: &str, kind: &str) -> rusqlite::Result<usize> {
    db::exec(
        conn,
        Query::insert()
            .into_table(Edge::Table)
            .columns([Edge::A, Edge::B, Edge::Kind])
            .values_panic([a.into(), b.into(), kind.into()])
            .on_conflict(OnConflict::new().do_nothing().to_owned()),
    )
}

fn col<T: Iden + 'static, C: Iden + 'static>(table: T, column: C) -> Expr {
    Expr::col((table, column))
}

fn exists_in<T: Iden + Copy + 'static, C: Iden + Copy + 'static>(
    table: T,
    column: C,
    equals: Expr,
) -> SelectStatement {
    Query::select()
        .expr(Expr::val(1))
        .from(table)
        .and_where(col(table, column).eq(equals))
        .to_owned()
}

/// Fills base_public, api_sym, hidden_sym, the `member` edges and leak_target.
pub fn derive(conn: &Connection) -> rusqlite::Result<()> {
    let visible = |s: &mut SelectStatement| {
        s.and_where(col(Symbol::Table, Symbol::Visibility).is_in(["public", "protected"]))
            .and_where(col(Symbol::Table, Symbol::Internal).eq(0));
    };

    // Visible: public/protected, not internal, and every ancestor visible.
    let mut anchor = Query::select()
        .column((Symbol::Table, Symbol::Id))
        .from(Symbol::Table)
        .and_where(col(Symbol::Table, Symbol::ParentId).is_null())
        .to_owned();
    visible(&mut anchor);
    let mut step = Query::select()
        .column((Symbol::Table, Symbol::Id))
        .from(Symbol::Table)
        .join(
            JoinType::InnerJoin,
            P::Table,
            col(Symbol::Table, Symbol::ParentId).equals((P::Table, P::Id)),
        )
        .to_owned();
    visible(&mut step);
    anchor.union(UnionType::Distinct, step);
    let walk = CommonTableExpression::new()
        .table_name(P::Table)
        .columns([P::Id])
        .query(anchor)
        .to_owned();
    let base = Query::insert()
        .into_table(BasePublic::Table)
        .columns([BasePublic::Id])
        .select_from(Query::select().column(P::Id).from(P::Table).to_owned())
        .expect("columns match")
        .to_owned();
    let base = base.with(WithClause::new().recursive(true).cte(walk).to_owned());
    db::exec(conn, &base)?;

    // Public API: visible symbols; in explicit mode only those that carry a marker.
    db::exec(
        conn,
        Query::insert()
            .into_table(ApiSym::Table)
            .columns([ApiSym::Id])
            .select_from(
                Query::select()
                    .column((Symbol::Table, Symbol::Id))
                    .from(Symbol::Table)
                    .join(
                        JoinType::InnerJoin,
                        BasePublic::Table,
                        col(BasePublic::Table, BasePublic::Id).equals((Symbol::Table, Symbol::Id)),
                    )
                    .and_where(
                        Expr::SubQuery(
                            None,
                            Box::new(
                                Query::select()
                                    .column(Config::Explicit)
                                    .from(Config::Table)
                                    .to_owned()
                                    .into(),
                            ),
                        )
                        .eq(0)
                        .or(col(Symbol::Table, Symbol::Marked).eq(1)),
                    )
                    .to_owned(),
            )
            .expect("columns match"),
    )?;

    db::exec(
        conn,
        Query::insert()
            .into_table(HiddenSym::Table)
            .columns([HiddenSym::Id])
            .select_from(
                Query::select()
                    .column((Symbol::Table, Symbol::Id))
                    .from(Symbol::Table)
                    .and_where(
                        Expr::exists(exists_in(
                            ApiSym::Table,
                            ApiSym::Id,
                            col(Symbol::Table, Symbol::Id),
                        ))
                        .not(),
                    )
                    .to_owned(),
            )
            .expect("columns match"),
    )?;

    // A symbol exposes its visible members.
    db::exec(
        conn,
        Query::insert()
            .into_table(Edge::Table)
            .columns([Edge::A, Edge::B, Edge::Kind])
            .select_from(
                Query::select()
                    .column((Symbol::Table, Symbol::ParentId))
                    .column((Symbol::Table, Symbol::Id))
                    .expr(Expr::val(KIND_MEMBER))
                    .from(Symbol::Table)
                    .join(
                        JoinType::InnerJoin,
                        BasePublic::Table,
                        col(BasePublic::Table, BasePublic::Id).equals((Symbol::Table, Symbol::Id)),
                    )
                    .and_where(col(Symbol::Table, Symbol::ParentId).is_not_null())
                    .to_owned(),
            )
            .expect("columns match")
            .on_conflict(OnConflict::new().do_nothing().to_owned()),
    )?;

    db::exec(
        conn,
        Query::insert()
            .into_table(LeakTarget::Table)
            .columns([LeakTarget::NodeId, LeakTarget::Rule])
            .select_from(
                Query::select()
                    .column(Node::Id)
                    .expr(Expr::val(RULE_DEPENDENCY_LEAK))
                    .from(Node::Table)
                    .and_where(Expr::col(Node::Origin).eq("external"))
                    .and_where(Expr::col(Node::Allowed).eq(0))
                    .to_owned(),
            )
            .expect("columns match"),
    )?;

    db::exec(
        conn,
        Query::insert()
            .into_table(LeakTarget::Table)
            .columns([LeakTarget::NodeId, LeakTarget::Rule])
            .select_from(
                Query::select()
                    .column(HiddenSym::Id)
                    .expr(Expr::val(RULE_INTERNAL_LEAK))
                    .from(HiddenSym::Table)
                    .and_where(
                        Expr::col(HiddenSym::Id).in_subquery(
                            Query::select()
                                .column(Symbol::Id)
                                .from(Symbol::Table)
                                .and_where(Expr::col(Symbol::Kind).ne("package"))
                                .to_owned(),
                        ),
                    )
                    .to_owned(),
            )
            .expect("columns match"),
    )?;
    Ok(())
}

fn separator() -> Expr {
    Func::cust("char").arg(PATH_SEPARATOR_CODE).into()
}

fn joined(path: Expr, next: Expr) -> Expr {
    Func::cust("concat").args([path, separator(), next]).into()
}

/// Shortest path from each public-API seed to each leaked type.
///
/// With `all_reaching` off the walk stops at public-API symbols (each reports its own signature)
/// and a seed does not step into its own members; on, it is the raw closure and every enclosing
/// symbol reports too. Depth is bounded at [`MAX_DEPTH`]; paths never revisit a node. `hidden`
/// counts non-public-API symbols on the path: an internal leak is reported only for the first
/// one (hidden = 1), a dependency leak at any hidden count.
pub fn paths(all_reaching: bool) -> WithQuery {
    let hidden = |node: Expr| Expr::exists(exists_in(HiddenSym::Table, HiddenSym::Id, node));

    let mut anchor = Query::select()
        .column((ApiSym::Table, ApiSym::Id))
        .column((Edge::Table, Edge::B))
        .expr(Expr::val(1))
        .expr(joined(
            col(ApiSym::Table, ApiSym::Id),
            col(Edge::Table, Edge::B),
        ))
        .expr(hidden(col(Edge::Table, Edge::B)))
        .from(ApiSym::Table)
        .join(
            JoinType::InnerJoin,
            Edge::Table,
            col(Edge::Table, Edge::A).equals((ApiSym::Table, ApiSym::Id)),
        )
        .to_owned();
    if !all_reaching {
        anchor.and_where(col(Edge::Table, Edge::Kind).ne(KIND_MEMBER));
    }

    let mut step = Query::select()
        .column((Walk::Table, Walk::Seed))
        .column((Edge::Table, Edge::B))
        .expr(col(Walk::Table, Walk::Depth).add(1))
        .expr(joined(
            col(Walk::Table, Walk::Path),
            col(Edge::Table, Edge::B),
        ))
        .expr(col(Walk::Table, Walk::Hidden).add(hidden(col(Edge::Table, Edge::B))))
        .from(Walk::Table)
        .join(
            JoinType::InnerJoin,
            Edge::Table,
            col(Edge::Table, Edge::A).equals((Walk::Table, Walk::Node)),
        )
        .and_where(col(Walk::Table, Walk::Depth).lt(MAX_DEPTH))
        .and_where(
            Func::cust("instr")
                .args([
                    joined_ends(col(Walk::Table, Walk::Path)),
                    joined_ends(col(Edge::Table, Edge::B)),
                ])
                .eq(0),
        )
        .to_owned();
    if !all_reaching {
        step.and_where(
            Expr::exists(exists_in(
                ApiSym::Table,
                ApiSym::Id,
                col(Walk::Table, Walk::Node),
            ))
            .not(),
        );
    }
    anchor.union(UnionType::All, step);

    let walk = CommonTableExpression::new()
        .table_name(Walk::Table)
        .columns([
            Walk::Seed,
            Walk::Node,
            Walk::Depth,
            Walk::Path,
            Walk::Hidden,
        ])
        .query(anchor)
        .to_owned();

    let mut window = WindowStatement::partition_by((Walk::Table, Walk::Seed));
    window.add_partition_by(col(Walk::Table, Walk::Node));
    window.add_partition_by(col(LeakTarget::Table, LeakTarget::Rule));
    window.order_by((Walk::Table, Walk::Depth), Order::Asc);
    window.order_by((Walk::Table, Walk::Path), Order::Asc);
    let ranked_select = Query::select()
        .column((Walk::Table, Walk::Seed))
        .column((Walk::Table, Walk::Node))
        .column((LeakTarget::Table, LeakTarget::Rule))
        .column((Walk::Table, Walk::Path))
        .expr_window_as(Func::cust("ROW_NUMBER"), window, Ranked::Rn)
        .from(Walk::Table)
        .join(
            JoinType::InnerJoin,
            LeakTarget::Table,
            col(LeakTarget::Table, LeakTarget::NodeId).equals((Walk::Table, Walk::Node)),
        )
        .cond_where(
            Expr::col((LeakTarget::Table, LeakTarget::Rule))
                .eq(RULE_DEPENDENCY_LEAK)
                .or(col(Walk::Table, Walk::Hidden).eq(1)),
        )
        .to_owned();
    let ranked = CommonTableExpression::new()
        .table_name(Ranked::Table)
        .columns([
            Ranked::Seed,
            Ranked::Node,
            Ranked::Rule,
            Ranked::Path,
            Ranked::Rn,
        ])
        .query(ranked_select)
        .to_owned();

    Query::select()
        .column((Ranked::Table, Ranked::Seed))
        .column((Ranked::Table, Ranked::Node))
        .column((Ranked::Table, Ranked::Rule))
        .column((Ranked::Table, Ranked::Path))
        .column((Node::Table, Node::Text))
        .column((Node::Table, Node::Origin))
        .from(Ranked::Table)
        .join(
            JoinType::LeftJoin,
            Node::Table,
            col(Node::Table, Node::Id).equals((Ranked::Table, Ranked::Node)),
        )
        .and_where(col(Ranked::Table, Ranked::Rn).eq(1))
        .order_by((Ranked::Table, Ranked::Rule), Order::Asc)
        .order_by((Ranked::Table, Ranked::Seed), Order::Asc)
        .order_by((Ranked::Table, Ranked::Node), Order::Asc)
        .to_owned()
        .with(
            WithClause::new()
                .recursive(true)
                .cte(walk)
                .cte(ranked)
                .to_owned(),
        )
}

/// `sep || x || sep`, so a whole node id can be searched for inside a path.
fn joined_ends(x: Expr) -> Expr {
    Func::cust("concat")
        .args([separator(), x, separator()])
        .into()
}
