//! Groups values by key without mutating anything, keeping each key's values in input order.

use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

/// Key and value pairs, to be grouped into one list of values per key.
pub(crate) struct Groups<K, V> {
    pairs: Vec<(K, V)>,
}

impl<K: Ord + Clone + Hash, V: Clone> Groups<K, V> {
    /// Collects the pairs in the order they are given.
    pub(crate) fn of(pairs: impl IntoIterator<Item = (K, V)>) -> Self {
        Groups {
            pairs: pairs.into_iter().collect(),
        }
    }

    /// The values of each key, in the order the pairs were given.
    pub(crate) fn into_map(self) -> HashMap<K, Vec<V>> {
        let ordered: Vec<((K, usize), V)> = self
            .pairs
            .into_iter()
            .enumerate()
            .map(|(seq, (key, value))| ((key, seq), value))
            .collect::<BTreeMap<_, _>>()
            .into_iter()
            .collect();
        ordered
            .chunk_by(|a, b| a.0.0 == b.0.0)
            .map(|group| {
                let key = group[0].0.0.clone();
                (key, group.iter().map(|entry| entry.1.clone()).collect())
            })
            .collect()
    }
}
