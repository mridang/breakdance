//! Breakage rule `RETURN_TYPE_CHANGED`.

use super::facts::{Transition, same_written};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// The result a callable yields, as the snapshot spells it. A callable with no written return type
/// yields `()`. An async callable yields the future of its written result, `impl Future<Output =
/// ...>`, which is how a non-async callable spells the same result when it returns a future.
pub struct Yielded<'a> {
    symbol: &'a Symbol,
}

impl<'a> Yielded<'a> {
    /// The result of `symbol`.
    pub fn of(symbol: &'a Symbol) -> Self {
        Self { symbol }
    }

    /// The result as written, such as `()`, `u8` or `impl Future<Output = ()>`.
    pub fn text(&self) -> String {
        self.symbol.returns().unwrap_or("()").to_string()
    }

    /// The result as a future, for comparing an async callable with a non-async one. An async
    /// callable yields the future of its result. A non-async callable yields its written result,
    /// unless that is a bare `impl Future`, whose output the snapshot does not write: then there is
    /// nothing to compare, and none is returned.
    pub fn future(&self) -> Option<String> {
        if self.symbol.has_modifier("async") {
            return Some(format!("impl Future<Output = {}>", self.text()));
        }
        match self.symbol.returns() {
            Some("impl Future") => None,
            _ => Some(self.text()),
        }
    }
}

/// A public function or method changed its result.
///
/// Example: `fn len(&self) -> usize` becomes `fn len(&self) -> u64`, or `fn ping(&self)` gains
/// `-> u8`. Trait methods are checked the same way.
///
/// Why it breaks: callers that use the old result type no longer compile, and callers that
/// discard a unit result may stop compiling when it becomes a value.
///
/// Exceptions: callables that record no return type on either side, which both yield `()`, and an
/// async callable against the non-async one that returns the same future.
pub struct ReturnTypeChanged;

impl ReturnTypeChanged {
    /// The two results this rule compares for one pair of callables. Both are written results when
    /// the asyncness is the same, and futures when only the asyncness differs. None when there is
    /// nothing to compare, such as a bare `impl Future` against an async callable.
    pub(crate) fn compared(old: &Symbol, new: &Symbol) -> Option<(String, String)> {
        if old.has_modifier("async") == new.has_modifier("async") {
            let (before, after) = (Yielded::of(old).text(), Yielded::of(new).text());
            let equivalent = same_written(old, new, &before, &after)
                || opaque_to_concrete(&before, &after)
                || strengthened(&before, &after);
            return (!equivalent).then_some((before, after));
        }
        Some((Yielded::of(old).future()?, Yielded::of(new).future()?))
    }
}

/// Whether an opaque `impl Trait` result became a concrete type. Callers could only use the result
/// through the trait, and the concrete type keeps that trait, so nothing they wrote stops
/// compiling. A bare `impl Future` is left to the async rules.
fn opaque_to_concrete(before: &str, after: &str) -> bool {
    before.starts_with("impl ") && !before.starts_with("impl Future") && !after.starts_with("impl ")
}

/// Whether the new result only adds auto traits to the old one, such as `+ Send` on a trait
/// object. Every caller of the old result still accepts the new one.
fn strengthened(before: &str, after: &str) -> bool {
    let without = ["Send", "Sync"]
        .iter()
        .fold(after.to_string(), |text, auto| {
            text.replace(&format!(" + {auto}"), "")
        });
    without == before && after != before
}

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "public {symbol} changed result type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .filter_map(|p| {
                let (before, after) = Self::compared(p.old, p.new)?;
                Transition::between(None, Some(&before), Some(&after))
                    .map(|t| Hit::about(p.new, t.describe()).change(t.before(), t.after()))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "return_type_changed.test.rs"]
mod tests;
