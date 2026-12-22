//! The value of an enum variant's discriminant, as rustdoc writes it, read as a number so that the
//! same value written two ways (`2`, `0x2`) compares equal.

use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;

/// The discriminant a variant's documentation writes, such as `2` or `0x2`.
pub struct DiscriminantValue<'a> {
    text: &'a str,
}

impl<'a> DiscriminantValue<'a> {
    /// The discriminant the variant `symbol` records, when its page writes one.
    pub fn of(symbol: &'a Symbol) -> Option<Self> {
        symbol.value().map(|text| Self { text })
    }

    /// The discriminant the variant has in the snapshot, written or implied: a variant with no
    /// written discriminant is one more than the variant before it, and the first is zero. None
    /// when a written discriminant up to the variant is not a number.
    pub fn resolved(side: &'a Side, variant: &Symbol) -> Option<i128> {
        side.children(variant.parent()?)
            .into_iter()
            .filter(|sibling| sibling.source_kind() == "enum_case")
            .scan(0i128, |next, sibling| {
                let value = match sibling.value() {
                    Some(_) => Self::of(sibling)?.number()?,
                    None => *next,
                };
                *next = value + 1;
                Some((sibling.qualified(), value))
            })
            .find(|(qualified, _)| *qualified == variant.qualified())
            .map(|(_, value)| value)
    }

    /// The discriminant as a number, in decimal, `0x`, `0o` or `0b` form, with `_` separators and
    /// an optional leading minus. Anything else, such as a constant expression, has no number.
    pub fn number(&self) -> Option<i128> {
        let clean: String = self.text.trim().chars().filter(|c| *c != '_').collect();
        let (negative, digits) = match clean.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, clean.as_str()),
        };
        let magnitude = match digits.get(..2) {
            Some("0x") => i128::from_str_radix(&digits[2..], 16),
            Some("0o") => i128::from_str_radix(&digits[2..], 8),
            Some("0b") => i128::from_str_radix(&digits[2..], 2),
            _ => digits.parse::<i128>(),
        };
        magnitude.ok().map(|m| if negative { -m } else { m })
    }
}

#[cfg(test)]
#[path = "discriminant_value.test.rs"]
mod tests;
