//! Integer constant expressions in a phpDocumentor default, such as `101 + 5`. phpDocumentor prints
//! the source text, so the value PHP computes is worked out here, with `*` binding tighter than
//! `+` and `-`, which are left associative.

/// A chain of decimal integers joined by `+`, `-` and `*`: the first number, then each operator
/// with the number after it.
pub(crate) struct IntExpr {
    first: i64,
    rest: Vec<(char, i64)>,
}

impl IntExpr {
    /// Splits the text into its first number and the (operator, number) pairs after it. Whitespace
    /// is free, and any other character, or two numbers in a row, makes the text not an expression.
    pub(crate) fn parse(src: &str) -> Option<IntExpr> {
        let mut items: Vec<Result<i64, char>> = vec![];
        let mut digits = String::new();
        for c in src.chars().chain(std::iter::once(' ')) {
            if c.is_ascii_digit() {
                digits.push(c);
                continue;
            }
            if !digits.is_empty() {
                items.push(Ok(digits.parse().ok()?));
                digits.clear();
            }
            match c {
                '+' | '-' | '*' => items.push(Err(c)),
                c if c.is_whitespace() => {}
                _ => return None,
            }
        }
        let mut it = items.into_iter();
        let Some(Ok(first)) = it.next() else {
            return None;
        };
        let mut rest = vec![];
        while let Some(op) = it.next() {
            let (Err(op), Some(Ok(n))) = (op, it.next()) else {
                return None;
            };
            rest.push((op, n));
        }
        Some(IntExpr { first, rest })
    }

    /// The value of the expression, or `None` for a bare number or an overflowing result.
    pub(crate) fn value(&self) -> Option<i64> {
        if self.rest.is_empty() {
            return None;
        }
        let mut sum: i64 = 0;
        let mut sign: i64 = 1;
        let mut term = self.first;
        for &(op, n) in &self.rest {
            match op {
                '*' => term = term.checked_mul(n)?,
                _ => {
                    sum = sum.checked_add(sign.checked_mul(term)?)?;
                    sign = if op == '+' { 1 } else { -1 };
                    term = n;
                }
            }
        }
        sum.checked_add(sign.checked_mul(term)?)
    }
}

#[cfg(test)]
#[path = "int_expr.test.rs"]
mod tests;
