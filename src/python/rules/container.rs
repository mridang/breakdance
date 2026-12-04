//! The old-side container kinds of MEMBER_ADDED_TO_IMPLEMENTABLE: a Protocol, or an ABC with
//! abstract members.

use crate::ir::schema::{SymbolRow, modifiers_of, relations_of, type_row};
use crate::ir::vocab::{Modifier, RelationKind, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

/// The old-side container kinds whose implementers a new member breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Container {
    /// Every member of a Protocol is required of its structural implementers.
    Protocol,
    /// Only an abstract member of an ABC is required of its subclasses.
    AbstractBase,
}

/// The container kind of an old-side symbol, or `None` when adding members breaks nothing.
pub(super) fn container_of(conn: &Connection, owner: &SymbolRow) -> Result<Option<Container>> {
    if owner.kind == Some(SymbolKind::Protocol) {
        return Ok(Some(Container::Protocol));
    }
    if owner.kind != Some(SymbolKind::Class) {
        return Ok(None);
    }
    for relation in relations_of(conn, owner.id)? {
        if relation.kind != Some(RelationKind::Extends) {
            continue;
        }
        let text = type_row(conn, relation.type_id)?.text;
        if text == "ABC" || text == "abc.ABC" {
            return Ok(Some(Container::AbstractBase));
        }
    }
    Ok(None)
}

pub(super) fn is_abstract(conn: &Connection, symbol_id: i64) -> Result<bool> {
    Ok(modifiers_of(conn, symbol_id)?
        .iter()
        .any(|m| m.modifier == Some(Modifier::Abstract)))
}
