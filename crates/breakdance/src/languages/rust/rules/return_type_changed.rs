//! Breakage rule `RETURN_TYPE_CHANGED`.

use super::facts::{
    Transition, becomes_static, gained_auto_traits, implementable, owner_named, same_written,
};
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
/// Exceptions: callables that record no return type on either side, which both yield `()`, an
/// async callable against the non-async one that returns the same future, and, outside a trait, a
/// result that only got stricter: an `impl Trait` made a concrete type known to have its traits, an
/// added `Send` or `Sync`, or a lifetime made `'static`.
pub struct ReturnTypeChanged;

impl ReturnTypeChanged {
    /// The two results this rule compares for one pair of callables. Both are written results when
    /// the asyncness is the same, and futures when only the asyncness differs. None when there is
    /// nothing to compare, such as a bare `impl Future` against an async callable. A callable
    /// that is not a trait item may narrow its result: every caller still accepts it.
    /// Where `implementable` says the callable is an item of a trait, nothing is narrowed: an
    /// implementation of the trait must return the written type.
    pub(crate) fn compared_for(
        old: &Symbol,
        new: &Symbol,
        implementable: bool,
    ) -> Option<(String, String)> {
        if old.has_modifier("async") == new.has_modifier("async") {
            let (before, after) = (Yielded::of(old).text(), Yielded::of(new).text());
            let equivalent = same_written(old, new, &before, &after)
                || (!implementable && Self::owner_resolved(old, new, &before, &after))
                || (!implementable && narrowed(&before, &after));
            return (!equivalent).then_some((before, after));
        }
        Some((Yielded::of(old).future()?, Yielded::of(new).future()?))
    }

    /// Whether the two results are the same once `Self` is read as the name of the type that owns
    /// each callable. Inside a trait `Self` is the implementing type, so it is not resolved there.
    fn owner_resolved(old: &Symbol, new: &Symbol, before: &str, after: &str) -> bool {
        same_written(
            old,
            new,
            &owner_named(old, before),
            &owner_named(new, after),
        )
    }

    /// The results this rule compares for the pair, judged as the callable's owner allows.
    pub(crate) fn compared_in(
        change: &Change,
        old: &Symbol,
        new: &Symbol,
    ) -> Option<(String, String)> {
        Self::compared_for(old, new, implementable(change, new))
    }
}

/// Whether every caller of the old result accepts the new one, so the result only got stricter:
/// an opaque result made into a concrete type that has its traits, an auto trait added, or a
/// lifetime made `'static`.
fn narrowed(before: &str, after: &str) -> bool {
    opaque_to_concrete(before, after)
        || gained_auto_traits(before, after)
        || becomes_static(before, after)
}

/// Whether an opaque `impl Trait` result became a concrete type that is known to have every one of
/// its bounds. Callers could only use the result through the traits, so nothing they wrote stops
/// compiling. A type that is not known to have them, such as a `Vec` where an `Iterator` was
/// promised, leaves the callers that use the trait without a method. A bare `impl Future` is left
/// to the async rules.
fn opaque_to_concrete(before: &str, after: &str) -> bool {
    let Some(bounds) = before.strip_prefix("impl ") else {
        return false;
    };
    if before.starts_with("impl Future") || after.starts_with("impl ") {
        return false;
    }
    let bounds: Vec<&str> = bounds.split(" + ").map(str::trim).collect();
    bounds.iter().all(|bound| has_bound(after, bound))
}

/// Whether the concrete type is known to satisfy the bound. Only a few std types are known: the
/// std iterators that carry an item for `Iterator`, and the plain text and number types for the
/// formatting and auto-trait bounds.
fn has_bound(concrete: &str, bound: &str) -> bool {
    let plain = ["String", "&str", "bool", "char", "f32", "f64"]
        .iter()
        .chain(&["u8", "u16", "u32", "u64", "u128", "usize"])
        .chain(&["i8", "i16", "i32", "i64", "i128", "isize"])
        .any(|name| *name == concrete);
    if plain {
        return ["Send", "Sync", "Clone", "Display", "Debug", "ToString"].contains(&bound);
    }
    let (name, item) = match concrete.split_once('<') {
        Some((name, rest)) => (name, rest.trim_end_matches('>')),
        None => return false,
    };
    let iterator = [
        "Range",
        "RangeInclusive",
        "IntoIter",
        "Empty",
        "Once",
        "Repeat",
    ];
    let item_bound = bound
        .strip_prefix("Iterator<Item = ")
        .and_then(|rest| rest.strip_suffix('>'));
    iterator.contains(&name.rsplit("::").next().unwrap_or(name))
        && (bound == "Iterator" || item_bound == Some(item))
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
                let (before, after) = Self::compared_in(change, p.old, p.new)?;
                Transition::between(None, Some(&before), Some(&after))
                    .map(|t| Hit::about(p.new, t.describe()).change(t.before(), t.after()))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "return_type_changed.test.rs"]
mod tests;
