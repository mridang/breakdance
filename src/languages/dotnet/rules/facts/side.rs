//! One snapshot's symbols, keyed by qualified name.

use super::member::Member;
use std::collections::BTreeMap;

/// Every symbol of one snapshot, keyed by qualified name.
#[derive(Debug, Clone)]
pub(crate) struct Side(BTreeMap<String, Member>);

impl Side {
    /// The side holding the given symbols.
    pub(crate) fn new(members: BTreeMap<String, Member>) -> Self {
        Self(members)
    }

    /// The symbol with the given qualified name, when the snapshot has it.
    pub(crate) fn get(&self, qualified: &str) -> Option<&Member> {
        self.0.get(qualified)
    }

    /// Whether the snapshot has a symbol with the given qualified name.
    pub(crate) fn contains(&self, qualified: &str) -> bool {
        self.0.contains_key(qualified)
    }

    /// Every symbol, in qualified-name order.
    pub(crate) fn members(&self) -> impl Iterator<Item = &Member> {
        self.0.values()
    }
}
