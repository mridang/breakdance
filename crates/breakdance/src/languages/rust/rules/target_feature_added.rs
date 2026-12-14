//! Breakage rule `TARGET_FEATURE_ADDED`.

use super::facts::TargetFeatures;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public function or method requires a target feature it did not require before.
///
/// Example: `pub unsafe fn f()` becomes `#[target_feature(enable = "avx2")] pub unsafe fn f()`.
///
/// Why it breaks: a caller on a CPU without the feature runs code it was not allowed to run, so
/// the requirement must be documented as a new break. A feature the old version already enabled,
/// one it implies and one of the x86-64 baseline are not new requirements.
pub struct TargetFeatureAdded;

impl Compare for TargetFeatureAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TARGET_FEATURE_ADDED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .filter_map(|p| {
                let added = TargetFeatures::required_beyond(
                    &TargetFeatures::of(p.old),
                    &TargetFeatures::of(p.new),
                );
                (!added.is_empty()).then(|| {
                    Hit::about(
                        p.new,
                        format!("requires target feature {}", added.join(", ")),
                    )
                    .modifier("target-feature")
                })
            })
            .collect()
    }
}
