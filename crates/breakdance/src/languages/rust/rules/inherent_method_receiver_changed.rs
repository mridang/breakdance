//! Breakage rule `INHERENT_METHOD_RECEIVER_CHANGED`.

use super::trait_method_receiver_changed::{changed, mut_relaxed};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;
use std::collections::BTreeSet;

/// A method of a public type's inherent impl whose receiver changed, such as `&self` becoming
/// `&mut self`, or `self` taking the value instead of a reference.
///
/// Example: `pub fn value(&self) -> u8` becomes `pub fn value(&mut self) -> u8`.
///
/// Why it breaks: a caller that holds a shared reference, or that expects the value to stay usable
/// after the call, no longer compiles against the new receiver.
///
/// Exceptions: a receiver spelled the same way on both sides, `&mut self` that became `&self`,
/// which every call still satisfies, and methods of trait declarations,
/// which TRAIT_METHOD_RECEIVER_CHANGED reports.
pub struct InherentMethodReceiverChanged;

impl Compare for InherentMethodReceiverChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "INHERENT_METHOD_RECEIVER_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterPassingChanged, Code::ParameterTypeChanged],
        message: "public method {symbol} changed its receiver {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let traits: BTreeSet<String> = change
            .pairs(&["trait"])
            .into_iter()
            .map(|t| t.old.qualified().to_string())
            .collect();
        change
            .pairs(&["method"])
            .into_iter()
            .filter(|p| is_inherent(p.old.parent(), &traits))
            .filter_map(|p| {
                let (old, new) = (
                    p.old.shape().attribute("ext.self_receiver"),
                    p.new.shape().attribute("ext.self_receiver"),
                );
                if mut_relaxed(old, new) {
                    return None;
                }
                let (code, before, after) = changed(old, new)?;
                Some(
                    Hit::about(p.new, format!("from {before} to {after}"))
                        .code(code)
                        .parameter("self")
                        .change(before, after),
                )
            })
            .collect()
    }
}

/// Whether a method belongs to an inherent impl: its parent is a type, not one of the traits.
pub(crate) fn is_inherent(parent: Option<&str>, traits: &BTreeSet<String>) -> bool {
    parent.is_some_and(|parent| !traits.contains(parent))
}

#[cfg(test)]
#[path = "inherent_method_receiver_changed.test.rs"]
mod tests;
