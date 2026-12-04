//! The old-side containers whose implementers a new member breaks: a Protocol, or an ABC.

use crate::ir::schema::{SymbolRow, modifiers_of, relations_of, type_row};
use crate::ir::vocab::{Modifier, RelationKind, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

/// A container kind whose implementers a new member can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    /// Every member of a Protocol is required of its structural implementers.
    Protocol,
    /// Only an abstract member of an ABC is required of its subclasses.
    AbstractBase,
}

impl Container {
    /// The container kind of an old-side symbol, or `None` when adding members breaks nothing.
    pub fn of(conn: &Connection, owner: &SymbolRow) -> Result<Option<Container>> {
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

    /// Whether adding the member `member_id` to this container breaks its implementers. Every
    /// member of a Protocol does; only an abstract member of an ABC does.
    pub fn requires(self, conn: &Connection, member_id: i64) -> Result<bool> {
        match self {
            Container::Protocol => Ok(true),
            Container::AbstractBase => Ok(modifiers_of(conn, member_id)?
                .iter()
                .any(|m| m.modifier == Some(Modifier::Abstract))),
        }
    }

    /// The detail a finding names for a container with this qualified name.
    pub fn detail(self, name: &str) -> String {
        match self {
            Container::Protocol => format!("protocol {name}"),
            Container::AbstractBase => format!("abstract base class {name}"),
        }
    }
}
