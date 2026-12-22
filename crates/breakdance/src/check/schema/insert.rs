//! Row inserts for the reachability schema: config, symbols, nodes and edges.

use super::names::{Config, Edge, Node, Symbol};
use crate::store::db;
use rusqlite::Connection;
use sea_query::{OnConflict, Query};

/// Writes the single config row.
pub fn insert_config(conn: &Connection, explicit: bool) -> rusqlite::Result<usize> {
    db::exec(
        conn,
        Query::insert()
            .into_table(Config::Table)
            .columns([Config::Explicit])
            .values_panic([explicit.into()]),
    )
}

/// A symbol row, as the tables store it.
pub struct SymbolRow<'a> {
    pub id: &'a str,
    pub kind: String,
    pub name: &'a str,
    pub visibility: String,
    pub internal: bool,
    pub marked: bool,
    pub parent: Option<&'a str>,
}

/// Inserts a symbol row, ignoring a repeated id.
pub fn insert_symbol(conn: &Connection, row: SymbolRow<'_>) -> rusqlite::Result<usize> {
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
                row.id.into(),
                row.kind.into(),
                row.name.into(),
                row.visibility.into(),
                row.internal.into(),
                row.marked.into(),
                row.parent.map(str::to_string).into(),
            ])
            .on_conflict(OnConflict::new().do_nothing().to_owned()),
    )
}

/// Inserts a type node row, ignoring a repeated id.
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

/// Inserts an edge row, ignoring a repeated edge.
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
