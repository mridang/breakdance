//! The target features a function requires, and which of them a requirement already covers: a
//! feature implies the ones beneath it, and the x86-64 baseline is always enabled.

use super::Extension;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::BTreeSet;

/// The target features a function or method enables with `#[target_feature]`.
pub struct TargetFeatures(BTreeSet<String>);

impl TargetFeatures {
    /// The features a symbol enables.
    pub fn of(symbol: &Symbol) -> Self {
        Self(
            Extension::list(symbol, "target_features")
                .into_iter()
                .collect(),
        )
    }

    /// The features each feature implies, one step down.
    const IMPLIES: &'static [(&'static str, &'static str)] = &[
        ("avx2", "avx"),
        ("avx", "sse4.2"),
        ("sse4.2", "sse4.1"),
        ("sse4.1", "ssse3"),
        ("ssse3", "sse3"),
        ("sse3", "sse2"),
        ("sse2", "sse"),
    ];

    /// The features that are always enabled on x86-64, so a requirement for them is no change.
    const BASELINE: &'static [&'static str] = &["sse", "sse2"];

    /// The features a set enables, with every feature it implies.
    fn expand(set: BTreeSet<String>) -> BTreeSet<String> {
        let implied: BTreeSet<String> = set
            .iter()
            .flat_map(|feature| {
                Self::IMPLIES
                    .iter()
                    .filter(move |(from, _)| from == feature)
                    .map(|(_, to)| to.to_string())
            })
            .collect();
        let next: BTreeSet<String> = set.union(&implied).cloned().collect();
        if next.len() == set.len() {
            set
        } else {
            Self::expand(next)
        }
    }

    /// The features `new` requires that `old` did not already enable, directly, through what it
    /// implies, or as part of the baseline. Empty when the new version asks for nothing more.
    pub fn required_beyond(old: &Self, new: &Self) -> Vec<String> {
        let covered = Self::expand(old.0.clone());
        new.0
            .iter()
            .filter(|feature| !covered.contains(*feature))
            .filter(|feature| !Self::BASELINE.contains(&feature.as_str()))
            .cloned()
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "target_features.test.rs"]
mod tests;
