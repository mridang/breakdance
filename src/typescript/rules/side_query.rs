//! Queries over a loaded side: which containers exist, which ancestors are public, and the public
//! members.

use super::side::Side;
use crate::ir::schema::SymbolRow;
use crate::ir::vocab::Visibility;

impl Side {
    /// True when a container of this name exists here with a container group.
    pub(crate) fn is_container(&self, qualified: &str) -> bool {
        self.by_qualified.get(qualified).is_some_and(|ids| {
            ids.iter().any(|&i| {
                self.members[i]
                    .group
                    .is_some_and(super::group::Group::is_container)
            })
        })
    }

    /// Every ancestor of the symbol is public (the root has no ancestors).
    pub(crate) fn ancestors_public(&self, row: &SymbolRow) -> bool {
        match row.parent_id {
            Some(id) => self.by_id.get(&id).is_some_and(|&i| {
                let parent = &self.members[i].row;
                parent.visibility == Some(Visibility::Public) && self.ancestors_public(parent)
            }),
            None => row.parent_name.as_deref().unwrap_or("").is_empty(),
        }
    }

    /// The old side's public members whose ancestors are public and whose container is a
    /// container on both sides (the root always is).
    pub(crate) fn public_members(&self, other: &Side) -> Vec<usize> {
        (0..self.members.len())
            .filter(|&i| {
                let row = &self.members[i].row;
                let parent = row.parent_name.as_deref().unwrap_or("");
                row.visibility == Some(Visibility::Public)
                    && self.ancestors_public(row)
                    && (parent.is_empty()
                        || (self.is_container(parent) && other.is_container(parent)))
            })
            .collect()
    }
}
