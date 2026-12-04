//! One symbol of one snapshot, read into the facts the rules compare.

use crate::ir::schema::{SymbolRow, modifiers_of, relations_of, type_row};
use crate::ir::vocab::{Modifier, SymbolKind, Visibility};
use crate::languages::php::rules::facts::attribute::Attribute;
use crate::languages::php::rules::facts::signature::Signature;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashSet;

/// One symbol of one snapshot, read into the facts the rules compare.
#[derive(Debug, Clone)]
pub(crate) struct Symbol {
    pub(crate) kind: Option<SymbolKind>,
    pub(crate) visibility: Option<Visibility>,
    /// Qualified name of the containing symbol, as the snapshot writes it.
    pub(crate) parent: Option<String>,
    /// Marked `@internal`.
    pub(crate) internal: bool,
    pub(crate) modifiers: HashSet<Modifier>,
    /// Native type text, `None` when the symbol has no type.
    pub(crate) ty: Option<String>,
    /// Value text, `None` when the symbol has none.
    pub(crate) value: Option<String>,
    /// Identity of each supertype: the resolved target, else the written text.
    pub(crate) supertypes: Vec<String>,
    pub(crate) signature: Option<Signature>,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
}

impl Symbol {
    /// Reads one symbol row, with its modifiers, supertypes and signature, into the facts.
    pub(crate) fn read(conn: &Connection, row: SymbolRow) -> Result<Self> {
        let modifiers = modifiers_of(conn, row.id)?
            .into_iter()
            .filter_map(|m| m.modifier)
            .collect();
        let supertypes = relations_of(conn, row.id)?
            .into_iter()
            .map(|relation| {
                let target = type_row(conn, relation.type_id)?;
                Ok(target.target_name.unwrap_or(target.text))
            })
            .collect::<Result<Vec<String>>>()?;
        let ty = match row.type_id {
            Some(id) => Some(type_row(conn, id)?.text),
            None => None,
        };
        Ok(Symbol {
            kind: row.kind,
            visibility: row.visibility,
            parent: row.parent_name,
            internal: row.internal,
            modifiers,
            ty,
            value: row.value,
            supertypes,
            signature: Signature::read(conn, row.id)?,
            file: row.file,
            line: row.line,
        })
    }

    /// True when the symbol has the given kind.
    pub(crate) fn is_kind(&self, kind: SymbolKind) -> bool {
        self.kind == Some(kind)
    }

    /// True when the symbol is a class, an interface or a trait.
    pub(crate) fn is_class_like(&self) -> bool {
        matches!(
            self.kind,
            Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Trait)
        )
    }

    /// True when the symbol is a callable: a method, constructor or function.
    pub(crate) fn is_callable(&self) -> bool {
        matches!(
            self.kind,
            Some(SymbolKind::Method | SymbolKind::Function | SymbolKind::Constructor)
        )
    }

    /// True when the symbol is reachable outside its class: anything but private.
    pub(crate) fn is_reachable_outside(&self) -> bool {
        self.visibility != Some(Visibility::Private)
    }

    /// True when the symbol carries the given modifier.
    pub(crate) fn has_modifier(&self, modifier: Modifier) -> bool {
        self.modifiers.contains(&modifier)
    }

    /// Rank of the visibility for reduction checks: public 2, protected 1, private 0. Only the
    /// three PHP levels have a rank.
    pub(crate) fn visibility_rank(&self) -> Option<u8> {
        match self.visibility {
            Some(Visibility::Public) => Some(2),
            Some(Visibility::Protected) => Some(1),
            Some(Visibility::Private) => Some(0),
            _ => None,
        }
    }

    /// The visibility word a message shows, empty when the symbol has none.
    pub(crate) fn visibility_word(&self) -> &'static str {
        self.visibility.map_or("", |v| v.as_str())
    }

    /// The declared return type text of a callable, `None` when it declares none.
    pub(crate) fn returns_text(&self) -> Option<&str> {
        self.signature.as_ref().and_then(|s| s.returns_text())
    }

    /// The attribute of a symbol that has no signature: its native type and value. A symbol with
    /// neither has no attribute row, so no check compares it.
    pub(crate) fn attribute(&self) -> Option<Attribute> {
        if self.signature.is_some() || (self.ty.is_none() && self.value.is_none()) {
            return None;
        }
        Some(Attribute {
            ty: self.ty.clone().unwrap_or_default(),
            value: self.value.clone().unwrap_or_default(),
        })
    }
}
