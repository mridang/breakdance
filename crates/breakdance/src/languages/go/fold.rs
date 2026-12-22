//! The value of a Go constant expression. The compiler evaluates a constant, so `2 * 3` and `6`
//! are the same constant, and so are `"hel" + "lo"` and `"hello"`: the pages are compared by the
//! folded value, not by how it is written.

/// The one interpreted string literal that a concatenation of interpreted string literals comes
/// to, such as `"hel" + "lo"` giving `"hello"`. None for any other text, including a raw string,
/// so the text stays as written.
pub(crate) fn string(expr: &str) -> Option<String> {
    let mut rest = expr.trim();
    let mut body = String::new();
    loop {
        let (literal, after) = literal_at(rest)?;
        body.push_str(literal);
        match after.trim_start().strip_prefix('+') {
            Some(next) => rest = next.trim_start(),
            None => return after.trim().is_empty().then(|| format!("\"{body}\"")),
        }
    }
}

/// The inside of the interpreted string literal the text starts with, and the text after it.
fn literal_at(text: &str) -> Option<(&str, &str)> {
    let inner = text.strip_prefix('"')?;
    let mut escaped = false;
    let end = inner.char_indices().find_map(|(at, c)| {
        let closes = c == '"' && !escaped;
        escaped = c == '\\' && !escaped;
        closes.then_some(at)
    })?;
    Some((&inner[..end], &inner[end + 1..]))
}

/// The decimal value of an integer constant expression made of integer literals, parentheses and
/// the operators `+ - * / % << >> & | ^ &^`, with the unary `+ - ^`. None for any other text,
/// for a division by zero and for a value that does not fit in 128 bits, so the text stays as
/// written.
pub(crate) fn integer(expr: &str) -> Option<String> {
    let mut parser = Parser { rest: expr.trim() };
    let value = parser.binary(0)?;
    parser.rest.trim().is_empty().then(|| value.to_string())
}

/// A recursive-descent reader over the text left to read.
struct Parser<'a> {
    rest: &'a str,
}

impl Parser<'_> {
    /// The binary operators, by the precedence Go gives them, longest spelling first.
    const OPERATORS: [(&'static str, u8); 11] = [
        ("&^", 5),
        ("<<", 5),
        (">>", 5),
        ("*", 5),
        ("/", 5),
        ("%", 5),
        ("&", 5),
        ("+", 4),
        ("-", 4),
        ("|", 4),
        ("^", 4),
    ];

    /// The value of the operators at `floor` precedence or higher, applied left to right.
    fn binary(&mut self, floor: u8) -> Option<i128> {
        let mut left = self.unary()?;
        loop {
            let text = self.rest.trim_start();
            let Some((op, level)) = Self::OPERATORS
                .iter()
                .find(|(op, level)| text.starts_with(op) && *level >= floor.max(1))
            else {
                return Some(left);
            };
            self.rest = &text[op.len()..];
            let right = self.binary(level + 1)?;
            left = Self::apply(op, left, right)?;
        }
    }

    /// The result of `left op right`, none on overflow or division by zero.
    fn apply(op: &str, left: i128, right: i128) -> Option<i128> {
        match op {
            "+" => left.checked_add(right),
            "-" => left.checked_sub(right),
            "*" => left.checked_mul(right),
            "/" => left.checked_div(right),
            "%" => left.checked_rem(right),
            "&" => Some(left & right),
            "|" => Some(left | right),
            "^" => Some(left ^ right),
            "&^" => Some(left & !right),
            "<<" => u32::try_from(right)
                .ok()
                .filter(|n| *n < 127)
                .and_then(|n| {
                    let shifted = left.checked_shl(n)?;
                    (shifted >> n == left).then_some(shifted)
                }),
            ">>" => u32::try_from(right).ok().map(|n| left >> n.min(127)),
            _ => None,
        }
    }

    /// An operand: a literal, a parenthesised expression, or a unary operator applied to one.
    fn unary(&mut self) -> Option<i128> {
        let text = self.rest.trim_start();
        let first = text.chars().next()?;
        if first == '(' {
            self.rest = &text[1..];
            let value = self.binary(0)?;
            self.rest = self.rest.trim_start().strip_prefix(')')?;
            return Some(value);
        }
        if matches!(first, '+' | '-' | '^') {
            self.rest = &text[1..];
            let value = self.unary()?;
            return match first {
                '+' => Some(value),
                '-' => value.checked_neg(),
                _ => Some(!value),
            };
        }
        let end = text
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(text.len());
        let (literal, rest) = text.split_at(end);
        self.rest = rest;
        Self::literal(literal)
    }

    /// The value of an integer literal in decimal, hexadecimal, octal or binary, with `_`
    /// between its digits.
    fn literal(text: &str) -> Option<i128> {
        let digits = text.replace('_', "");
        let lower = digits.to_ascii_lowercase();
        let (radix, body) = match lower.as_bytes() {
            [b'0', b'x', ..] => (16, &lower[2..]),
            [b'0', b'b', ..] => (2, &lower[2..]),
            [b'0', b'o', ..] => (8, &lower[2..]),
            [b'0', _, ..] => (8, &lower[1..]),
            _ => (10, lower.as_str()),
        };
        if body.is_empty() || text.starts_with('_') || text.ends_with('_') {
            return None;
        }
        i128::from_str_radix(body, radix).ok()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "fold.test.rs"]
mod tests;
