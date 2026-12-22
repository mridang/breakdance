//! Breakage rule `REPR_INTEGER_CHANGED`.

use super::facts::{Extension, Transition};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// The integer types a `repr` can name.
const INTEGERS: [&str; 12] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];

/// A public enum changes the integer type of its `repr`.
///
/// Example: `#[repr(u8)] pub enum Level { Low, High }` becomes `#[repr(u16)] pub enum Level { Low,
/// High }`, or loses its `#[repr(u8)]`.
///
/// Why it breaks: the integer type fixes the size of the enum and the type its variants cast to,
/// so a transmute, an FFI declaration or an `as` cast written for the old type no longer matches.
///
/// Exceptions: enums that had no integer `repr` before, whose layout was never promised, and a
/// `repr` that only changes in what is not an integer, such as `C` or `align`.
pub struct ReprIntegerChanged;

impl ReprIntegerChanged {
    /// The integer type the repr list names, when it names one.
    fn integer(repr: &[String]) -> Option<&str> {
        repr.iter()
            .map(String::as_str)
            .find(|name| INTEGERS.contains(name))
    }
}

impl Compare for ReprIntegerChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "REPR_INTEGER_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "public {symbol} changed the integer type of its repr: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["enum"])
            .into_iter()
            .filter_map(|p| {
                let (old, new) = (
                    Extension::list(p.old, "repr"),
                    Extension::list(p.new, "repr"),
                );
                let before = Self::integer(&old)?;
                let after = Self::integer(&new).unwrap_or("none");
                Transition::between(None, Some(before), Some(after))
                    .map(|t| Hit::about(p.new, t.describe()).change(t.before(), t.after()))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "repr_integer_changed.test.rs"]
mod tests;
