//! Breakage rule `TRAIT_METHOD_RECEIVER_CHANGED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;
use std::collections::BTreeSet;

/// A method of a public trait whose receiver changed, such as `&self` becoming `&mut self`.
///
/// Example: `fn owned_to_mut(self)` becomes `fn owned_to_mut(&mut self)` in `pub trait Shape`.
///
/// Why it breaks: every implementor must write the method with the receiver the trait now
/// declares, and a caller that relies on the old receiver may no longer compile.
///
/// Exceptions: a receiver spelled the same way on both sides, and methods of inherent impls.
pub struct TraitMethodReceiverChanged;

impl Compare for TraitMethodReceiverChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_METHOD_RECEIVER_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterPassingChanged, Code::ParameterTypeChanged],
        message: "public trait method {symbol} changed its receiver {detail}",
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
            .filter(|p| p.old.parent().is_some_and(|parent| traits.contains(parent)))
            .filter_map(|p| {
                let (before, after) = changed(
                    p.old.shape().attribute("ext.self_receiver"),
                    p.new.shape().attribute("ext.self_receiver"),
                )?;
                Some(Hit::about(p.new, format!("from {before} to {after}")))
            })
            .collect()
    }
}

/// The receiver of a method as written, read from its `self_receiver` attribute: its kind and its
/// text, such as `("ref_mut", "&mut self")`.
fn receiver(attribute: Option<&str>) -> Option<(String, String)> {
    let value: serde_json::Value = serde_json::from_str(attribute?).ok()?;
    Some((
        value["kind"].as_str()?.to_string(),
        value["text"].as_str()?.to_string(),
    ))
}

/// The receivers as written, before and after, when the method takes a different one: another
/// kind, or a typed receiver such as `self: Box<Self>` spelled another way.
pub(crate) fn changed(old: Option<&str>, new: Option<&str>) -> Option<(String, String)> {
    let (old_kind, old_text) = receiver(old)?;
    let (new_kind, new_text) = receiver(new)?;
    let differs = old_kind != new_kind || (old_kind == "typed" && old_text != new_text);
    differs.then_some((old_text, new_text))
}

#[cfg(test)]
#[path = "trait_method_receiver_changed.test.rs"]
mod tests;
