//! The base classes of a class, compared by canonical name.

use super::comparison::Comparison;
use crate::ir::schema::{SymbolRow, relations_of, type_row};
use crate::ir::vocab::RelationKind;
use anyhow::Result;
use rusqlite::Connection;

/// The canonical names of the bases of one class, in declaration order.
pub struct Bases(Vec<String>);

impl Bases {
    /// The bases of a class with these canonical names.
    pub fn new(names: Vec<String>) -> Self {
        Bases(names)
    }

    /// The bases of this class that `new` does not list.
    pub fn missing_in(&self, new: &Bases) -> Vec<String> {
        self.0
            .iter()
            .filter(|base| !new.0.contains(base))
            .cloned()
            .collect()
    }
}

impl Comparison {
    /// The canonical names of the bases of a class on one side of the comparison.
    pub fn bases_of(&self, conn: &Connection, old: bool, class: &SymbolRow) -> Result<Bases> {
        relations_of(conn, class.id)?
            .iter()
            .filter(|relation| relation.kind == Some(RelationKind::Extends))
            .map(|relation| -> Result<String> {
                let text = type_row(conn, relation.type_id)?.text;
                self.canonical_base(conn, old, class, &text)
            })
            .collect::<Result<Vec<_>>>()
            .map(Bases::new)
    }
}
