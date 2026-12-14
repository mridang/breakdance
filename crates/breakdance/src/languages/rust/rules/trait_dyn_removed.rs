//! Breakage rule `TRAIT_DYN_REMOVED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public trait stopped being dyn compatible: `ext.dyn_compatible` went from true to false.
///
/// Example: a method gained a generic parameter, so `dyn Shape` no longer compiles.
///
/// Why it breaks: every `Box<dyn Shape>` or `&dyn Shape` in downstream code stops compiling.
///
/// Exceptions: traits that were not dyn compatible in the old snapshot.
pub struct TraitDynRemoved;

impl Compare for TraitDynRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_DYN_REMOVED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "public trait {symbol} is {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["trait"])
            .into_iter()
            .filter(|p| {
                p.old.shape().attribute("ext.dyn_compatible") == Some("true")
                    && p.new.shape().attribute("ext.dyn_compatible") == Some("false")
            })
            .map(|p| {
                Hit::about(p.new, "no longer dyn compatible".to_string()).modifier("dyn-compatible")
            })
            .collect()
    }
}
