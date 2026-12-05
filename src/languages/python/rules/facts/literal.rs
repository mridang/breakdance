//! A literal value as an enum member writes it: an integer or a quoted string. Two literals compare
//! by their value, so the same number written two ways is not a change.

/// A literal value read from its text.
#[derive(Debug, PartialEq)]
pub(crate) enum Literal {
    /// An integer, in decimal, `0x`, `0o` or `0b` form, with `_` separators.
    Number(i128),
    /// A string written with single or double quotes, without its quotes.
    Text(String),
}

impl Literal {
    /// The literal a value's text writes, or `None` for anything else, such as `auto()` or `1 << 2`.
    pub(crate) fn of(text: &str) -> Option<Self> {
        let text = text.trim();
        let quoted = text.len() >= 2
            && (text.starts_with('"') || text.starts_with('\''))
            && text.ends_with(text.chars().next()?);
        if quoted {
            return Some(Literal::Text(text[1..text.len() - 1].to_string()));
        }
        let clean: String = text.chars().filter(|c| *c != '_').collect();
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
        magnitude
            .ok()
            .map(|m| Literal::Number(if negative { -m } else { m }))
    }

    /// Whether a member's value changed between two literals of the same kind. A number and a
    /// string are not compared, since neither reads as the other.
    pub(crate) fn changed(from: &str, to: &str) -> bool {
        match (Self::of(from), Self::of(to)) {
            (Some(Literal::Number(a)), Some(Literal::Number(b))) => a != b,
            (Some(Literal::Text(a)), Some(Literal::Text(b))) => a != b,
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "literal.test.rs"]
mod tests;
