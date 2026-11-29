//! Creates the empty tables and indexes of the reachability schema.

use super::columns::{flag, id_table, text};
use super::names::{ApiSym, BasePublic, Config, Edge, HiddenSym, LeakTarget, Node, Symbol};
use crate::store::db;
use rusqlite::Connection;
use sea_query::{ColumnDef, Iden, Index, Table};

#[derive(Iden, Clone, Copy)]
enum Idx {
    SymbolParent,
    NodeOrigin,
    EdgeB,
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
