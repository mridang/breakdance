//! The member sources the member pages declare, by owner and name. The first page of a member wins.

use super::DeclSource;
use std::collections::BTreeMap;

/// The annotations and `factory` flag each member's own page declares, keyed by (owner, name).
#[derive(Default)]
pub(crate) struct MemberSources(BTreeMap<(String, String), (Vec<String>, bool)>);

impl MemberSources {
    /// Records the source of a member unless an earlier page already did.
    pub(crate) fn keep_first(&mut self, name: &str, source: DeclSource) {
        self.0
            .entry((source.owner, name.to_string()))
            .or_insert((source.annotations, source.factory));
    }

    /// The annotations and `factory` flag declared for a member of `owner` named `name`.
    pub(crate) fn get(&self, owner: &str, name: &str) -> Option<&(Vec<String>, bool)> {
        self.0.get(&(owner.to_string(), name.to_string()))
    }
}
