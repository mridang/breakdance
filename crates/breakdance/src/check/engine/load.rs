//! Loads a snapshot into an in-memory database: symbols first, then mention edges, then the
//! derived sets.

use super::classify::{is_internal, marked_flags};
use super::edges::{Edges, mentioned};
use crate::check::policy::Policy;
use crate::check::schema;
use crate::model::Snapshot;
use anyhow::Result;
use rusqlite::Connection;

pub(super) fn load(snapshot: &Snapshot, policy: &Policy) -> Result<Connection> {
    let mut conn = Connection::open_in_memory()?;
    schema::create(&conn)?;
    let rules = policy.internal_rules(&snapshot.language);
    let marked = marked_flags(snapshot, policy);
    let tx = conn.transaction()?;
    schema::insert_config(&tx, policy.explicit())?;
    for (s, marked) in snapshot.symbols.iter().zip(&marked) {
        schema::insert_symbol(
            &tx,
            schema::SymbolRow {
                id: &s.id,
                kind: enum_text(&s.kind)?,
                name: &s.name,
                visibility: enum_text(&s.visibility)?,
                internal: is_internal(s, &rules),
                marked: *marked,
                parent: s.parent.as_deref(),
            },
        )?;
    }
    let edges = Edges { tx: &tx, policy };
    for s in &snapshot.symbols {
        for t in mentioned(s) {
            let n = edges.type_node(t)?;
            schema::insert_edge(&tx, &s.id, &n, schema::KIND_MENTION)?;
        }
    }
    schema::derive(&tx)?;
    tx.commit()?;
    Ok(conn)
}

pub(super) fn enum_text<T: serde::Serialize>(v: &T) -> Result<String> {
    Ok(serde_json::to_value(v)?
        .as_str()
        .unwrap_or_default()
        .to_string())
}
