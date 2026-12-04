//! One snapshot loaded for the rules, and the queries the rules ask of it: which containers and
//! interfaces exist, which ancestors are public, and which members are public.

use super::group::Group;
use super::member::Member;
use crate::ir::schema::{self, SymbolRow};
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;

/// One snapshot loaded for the rules: every symbol of it, read once.
pub(crate) struct Side {
    members: Vec<Member>,
}

impl Side {
    /// Loads every symbol of the snapshot with its facts.
    pub(crate) fn load(conn: &Connection, snapshot_id: i64) -> Result<Side> {
        let members = schema::symbols_of(conn, snapshot_id)?
            .into_iter()
            .map(|row| Member::load(conn, row))
            .collect::<Result<Vec<Member>>>()?;
        Ok(Side { members })
    }

    /// Every symbol of the snapshot.
    pub(crate) fn members(&self) -> &[Member] {
        &self.members
    }

    /// True when some symbol sits at this path.
    pub(crate) fn has_path(&self, path: &str) -> bool {
        self.members.iter().any(|m| m.path == path)
    }

    /// The symbols at this path, one per declaration.
    pub(crate) fn at_path(&self, path: &str) -> Vec<&Member> {
        self.members.iter().filter(|m| m.path == path).collect()
    }

    /// True when a container of this qualified name exists with a container group.
    pub(crate) fn is_container(&self, qualified: &str) -> bool {
        self.named(qualified)
            .iter()
            .any(|m| m.group.is_some_and(Group::is_container))
    }

    /// True when a symbol of this qualified name is an interface.
    pub(crate) fn is_interface(&self, qualified: &str) -> bool {
        self.named(qualified)
            .iter()
            .any(|m| m.group == Some(Group::Interface))
    }

    /// The symbols with this qualified name.
    fn named(&self, qualified: &str) -> Vec<&Member> {
        self.members
            .iter()
            .filter(|m| m.row.qualified_name == qualified)
            .collect()
    }

    /// Every ancestor of the symbol is public. The root has no ancestors.
    fn ancestors_public(&self, row: &SymbolRow) -> bool {
        match row.parent_id {
            Some(id) => self
                .members
                .iter()
                .find(|m| m.row.id == id)
                .is_some_and(|parent| {
                    parent.row.visibility == Some(Visibility::Public)
                        && self.ancestors_public(&parent.row)
                }),
            None => row.parent_name.as_deref().unwrap_or("").is_empty(),
        }
    }

    /// The public members whose ancestors are public and whose container is a container on both
    /// sides (the root always is).
    pub(crate) fn public_members(&self, other: &Side) -> Vec<&Member> {
        self.members
            .iter()
            .filter(|m| {
                let parent = m.parent_name();
                m.is_public()
                    && self.ancestors_public(&m.row)
                    && (parent.is_empty()
                        || (self.is_container(parent) && other.is_container(parent)))
            })
            .collect()
    }
}
