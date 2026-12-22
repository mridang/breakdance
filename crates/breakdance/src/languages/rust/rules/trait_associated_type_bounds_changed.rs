//! Breakage rule `TRAIT_ASSOCIATED_TYPE_BOUNDS_CHANGED`.

use super::facts::Transition;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;
use std::collections::BTreeSet;

/// The bounds of a public trait's associated type changed.
///
/// Example: `type T: Clone;` becomes `type T: Copy;`.
///
/// Why it breaks: a bound that is added must be met by every implementor, so an impl whose type is
/// `Clone` but not `Copy` stops compiling; a bound that is removed can no longer be relied on by
/// code that uses `T::clone`.
///
/// Exceptions: associated types that are new or gone, and bounds that only change their order.
pub struct TraitAssociatedTypeBoundsChanged;

impl Compare for TraitAssociatedTypeBoundsChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_ASSOCIATED_TYPE_BOUNDS_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "public {symbol} changed its bounds: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["type_alias"])
            .into_iter()
            .filter_map(|p| {
                let old = bounds(p.old.shape().attribute("ext.assoc_bounds"));
                let new = bounds(p.new.shape().attribute("ext.assoc_bounds"));
                if old == new {
                    return None;
                }
                let (before, after) = (written(&old), written(&new));
                Transition::between(None, Some(&before), Some(&after))
                    .map(|t| Hit::about(p.new, t.describe()).change(t.before(), t.after()))
            })
            .collect()
    }
}

/// The bounds of an associated type, read from its `assoc_bounds` attribute.
fn bounds(attribute: Option<&str>) -> BTreeSet<String> {
    attribute
        .and_then(|text| serde_json::from_str::<Vec<String>>(text).ok())
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// The bounds as written, or `(none)` when there are none.
fn written(bounds: &BTreeSet<String>) -> String {
    match bounds.is_empty() {
        true => "(none)".to_string(),
        false => bounds.iter().cloned().collect::<Vec<_>>().join(" + "),
    }
}

#[cfg(test)]
#[path = "trait_associated_type_bounds_changed.test.rs"]
mod tests;
