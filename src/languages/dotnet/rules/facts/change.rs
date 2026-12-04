//! The two snapshots of one comparison, and the questions the rules ask about them.

use super::hit::Hit;
use super::loader::SnapshotLoader;
use super::member::Member;
use super::pairing::Pairing;
use super::side::Side;
use crate::ir::rule::SnapshotPair;
use anyhow::Result;
use rusqlite::Connection;

/// The old and the new snapshot of one comparison.
#[derive(Debug, Clone)]
pub(crate) struct Change {
    /// The symbols of the old snapshot.
    old: Side,
    /// The symbols of the new snapshot.
    new: Side,
}

impl Change {
    /// Loads both snapshots of the pair from the database.
    pub(crate) fn load(conn: &Connection, pair: SnapshotPair) -> Result<Self> {
        Ok(Self {
            old: SnapshotLoader::new(conn, pair.old).side()?,
            new: SnapshotLoader::new(conn, pair.new).side()?,
        })
    }

    /// The API symbols of the old side that the new side still has, in qualified-name order.
    pub(crate) fn pairs(&self) -> Vec<Pairing<'_>> {
        self.old
            .members()
            .filter(|before| before.is_api())
            .filter_map(|before| {
                self.new
                    .get(&before.qualified)
                    .map(|after| Pairing::new(before, after))
            })
            .collect()
    }

    /// The old members that the new side no longer has and that `keep` accepts. A member the new
    /// side still has as a widened overload is not removed. Each hit is located at the old member.
    pub(crate) fn removed(&self, keep: impl Fn(&Member) -> bool) -> Vec<Hit> {
        self.old
            .members()
            .filter(|member| {
                keep(member)
                    && !self.new.contains(&member.qualified)
                    && !member.is_widened_in(&self.new)
            })
            .map(|member| member.hit(Vec::new()))
            .collect()
    }

    /// The new callable members that others must implement or inherit: members added to an
    /// existing interface, or abstract members added to an existing base type.
    pub(crate) fn added_obligations(&self) -> Vec<Hit> {
        self.new
            .members()
            .filter(|member| self.is_added_obligation(member))
            .map(|member| member.hit(Vec::new()))
            .collect()
    }

    /// Whether a new member is an API callable instance member that its parent, an API type on
    /// the old side, now obliges implementers or subclasses to provide.
    fn is_added_obligation(&self, member: &Member) -> bool {
        !self.old.contains(&member.qualified)
            && member.is_api()
            && member.is_callable()
            && !member.is_static()
            && self.parent_obliges(member)
    }

    /// Whether the old parent of the member is an API type that the member obliges others to
    /// provide: an interface whose member has no default implementation, or any abstract member.
    fn parent_obliges(&self, member: &Member) -> bool {
        let Some(parent) = member.parent.as_deref().and_then(|name| self.old.get(name)) else {
            return false;
        };
        parent.is_api()
            && ((parent.is_interface() && !member.has("default")) || member.is_abstract())
    }
}
