//! The value of a Go constant expression. The compiler evaluates a constant, so `2 * 3` and `6`
//! are the same constant, and so are `"hel" + "lo"` and `"hello"`: the pages are compared by the
//! folded value, not by how it is written.

/// The one interpreted string literal that a concatenation of string literals comes to, such as
/// `"hel" + "lo"` giving `"hello"`, with a raw literal read as the interpreted literal of the
/// same text. None for any other text, so the text stays as written.
pub(crate) fn string(expr: &str) -> Option<String> {
    let mut rest = expr.trim();
    let mut body = String::new();
    loop {
        let (literal, after) = literal_at(rest)?;
        body.push_str(&literal);
        match after.trim_start().strip_prefix('+') {
            Some(next) => rest = next.trim_start(),
            None => return after.trim().is_empty().then(|| format!("\"{body}\"")),
        }
    }
}

/// The inside of the string literal the text starts with, written as an interpreted literal would
/// be, and the text after it.
fn literal_at(text: &str) -> Option<(String, &str)> {
    match text.strip_prefix('`') {
        Some(inner) => raw_at(inner),
        None => interpreted_at(text),
    }
}

/// The inside of the raw string literal after its opening quote, escaped as an interpreted literal
/// would write it, and the text after it. None when it holds a control character that has no
/// escape here.
fn raw_at(inner: &str) -> Option<(String, &str)> {
    let (body, after) = inner.split_once('`')?;
    let escaped = body
        .chars()
        .filter(|c| *c != '\r')
        .map(|c| match c {
            '\\' => Some(String::from("\\\\")),
            '"' => Some(String::from("\\\"")),
            '\n' => Some(String::from("\\n")),
            '\t' => Some(String::from("\\t")),
            c if c.is_control() => None,
            c => Some(c.to_string()),
        })
        .collect::<Option<String>>()?;
    Some((escaped, after))
}

/// The inside of the interpreted string literal the text starts with, and the text after it.
fn interpreted_at(text: &str) -> Option<(String, &str)> {
    let inner = text.strip_prefix('"')?;
    let mut escaped = false;
    let end = inner.char_indices().find_map(|(at, c)| {
        let closes = c == '"' && !escaped;
        escaped = c == '\\' && !escaped;
        closes.then_some(at)
    })?;
    Some((inner[..end].to_string(), &inner[end + 1..]))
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

/// The decimal value of a float constant expression made of decimal literals, parentheses and the
/// operators `+ - * /`, with the unary `+ -`, so `1.0 / 2` is `0.5` and `2 * 0.25` is `0.5`. Two
/// integers divide as integers, and a result is a float when any operand is one. None for an
/// expression with no float literal, for any other text, for a division by zero, for a value that
/// does not fit or has no finite decimal form, so the text stays as written.
pub(crate) fn float(expr: &str) -> Option<String> {
    let mut reader = Exact { rest: expr.trim() };
    let value = reader.sum()?;
    let finished = reader.rest.trim().is_empty();
    (finished && value.float).then(|| value.decimal())?
}

/// An exact number: a fraction in lowest terms with a positive denominator, and whether the
/// constant is a float, which is a different kind of constant from an integer of the same value.
#[derive(Clone, Copy)]
struct Number {
    top: i128,
    bottom: i128,
    float: bool,
}

impl Number {
    /// The fraction `top / bottom` in lowest terms, none when the denominator is zero.
    fn of(top: i128, bottom: i128, float: bool) -> Option<Self> {
        let divisor = Self::gcd(top.checked_abs()?, bottom.checked_abs()?);
        let sign = bottom.signum();
        (bottom != 0).then_some(())?;
        Some(Self {
            top: top.checked_mul(sign)? / divisor,
            bottom: bottom.checked_mul(sign)? / divisor,
            float,
        })
    }

    /// The greatest common divisor of two non-negative numbers.
    fn gcd(left: i128, right: i128) -> i128 {
        match right {
            0 => left,
            _ => Self::gcd(right, left % right),
        }
    }

    /// The result of `left op right`, none on overflow or division by zero.
    fn apply(op: char, left: Self, right: Self) -> Option<Self> {
        let float = left.float || right.float;
        let (cross, other) = (
            left.top.checked_mul(right.bottom)?,
            right.top.checked_mul(left.bottom)?,
        );
        let bottoms = left.bottom.checked_mul(right.bottom);
        match op {
            '+' => Self::of(cross.checked_add(other)?, bottoms?, float),
            '-' => Self::of(cross.checked_sub(other)?, bottoms?, float),
            '*' => Self::of(left.top.checked_mul(right.top)?, bottoms?, float),
            '/' if float => Self::of(cross, other, true),
            '/' => Self::of(left.top.checked_div(right.top)?, 1, false),
            _ => None,
        }
    }

    /// The finite decimal text of a float, with at least one digit after the point, none when the
    /// fraction does not end or does not fit.
    fn decimal(&self) -> Option<String> {
        let places = (0..30).find(|n| {
            10i128
                .checked_pow(*n)
                .is_some_and(|scale| scale % self.bottom == 0)
        })?;
        let scale = 10i128.checked_pow(places)?;
        let scaled = self.top.checked_mul(scale / self.bottom)?.unsigned_abs();
        let places = places as usize;
        let text = format!("{scaled:0>width$}", width = places + 1);
        let (whole, fraction) = text.split_at(text.len() - places);
        let fraction = fraction.trim_end_matches('0');
        let sign = if self.top < 0 { "-" } else { "" };
        let fraction = if fraction.is_empty() { "0" } else { fraction };
        Some(format!("{sign}{whole}.{fraction}"))
    }
}

/// A recursive-descent reader of exact numbers over the text left to read.
struct Exact<'a> {
    rest: &'a str,
}

impl Exact<'_> {
    /// The terms joined by `+` and `-`, applied left to right.
    fn sum(&mut self) -> Option<Number> {
        let mut left = self.product()?;
        while let Some(op) = self.operator(['+', '-']) {
            left = Number::apply(op, left, self.product()?)?;
        }
        Some(left)
    }

    /// The operands joined by `*` and `/`, applied left to right.
    fn product(&mut self) -> Option<Number> {
        let mut left = self.operand()?;
        while let Some(op) = self.operator(['*', '/']) {
            left = Number::apply(op, left, self.operand()?)?;
        }
        Some(left)
    }

    /// The operator the text continues with when it is one of `ops`, which it consumes.
    fn operator(&mut self, ops: [char; 2]) -> Option<char> {
        let text = self.rest.trim_start();
        let op = text.chars().next().filter(|c| ops.contains(c))?;
        self.rest = &text[1..];
        Some(op)
    }

    /// A literal, a parenthesised sum, or a unary `+` or `-` applied to an operand.
    fn operand(&mut self) -> Option<Number> {
        let text = self.rest.trim_start();
        match text.chars().next()? {
            '(' => {
                self.rest = &text[1..];
                let value = self.sum()?;
                self.rest = self.rest.trim_start().strip_prefix(')')?;
                Some(value)
            }
            sign @ ('+' | '-') => {
                self.rest = &text[1..];
                let value = self.operand()?;
                let top = if sign == '-' {
                    value.top.checked_neg()?
                } else {
                    value.top
                };
                Number::of(top, value.bottom, value.float)
            }
            _ => {
                let end = text
                    .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                    .unwrap_or(text.len());
                let (literal, rest) = text.split_at(end);
                self.rest = rest;
                Self::literal(literal)
            }
        }
    }

    /// The value of a decimal literal, a float when it has a point.
    fn literal(text: &str) -> Option<Number> {
        let (whole, fraction) = match text.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (text, None),
        };
        let digits = format!("{whole}{}", fraction.unwrap_or_default());
        let plain = digits.bytes().all(|b| b.is_ascii_digit()) && !digits.is_empty();
        let octal = fraction.is_none() && whole.len() > 1 && whole.starts_with('0');
        let places = u32::try_from(fraction.map_or(0, str::len)).ok()?;
        (plain && !octal).then_some(())?;
        Number::of(
            digits.parse().ok()?,
            10i128.checked_pow(places)?,
            fraction.is_some(),
        )
    }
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
