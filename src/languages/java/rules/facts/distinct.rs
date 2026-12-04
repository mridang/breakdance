//! Drops repeated items, keeping the first occurrence of each in order.

use std::collections::HashMap;
use std::hash::Hash;

/// A list of items with each value kept once, where it first appears.
pub(crate) struct Distinct<T> {
    items: Vec<T>,
}

impl<T: Hash + Eq + Clone> Distinct<T> {
    /// Takes the items to deduplicate.
    pub(crate) fn of(items: Vec<T>) -> Self {
        Distinct { items }
    }

    /// The items with repeats removed, in the order of their first occurrence.
    pub(crate) fn into_vec(self) -> Vec<T> {
        let first: HashMap<&T, usize> = self
            .items
            .iter()
            .enumerate()
            .rev()
            .map(|(at, item)| (item, at))
            .collect();
        self.items
            .iter()
            .enumerate()
            .filter(|(at, item)| first[item] == *at)
            .map(|(_, item)| item.clone())
            .collect()
    }
}
