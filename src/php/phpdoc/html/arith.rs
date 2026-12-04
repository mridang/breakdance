//! Integer constant expressions in a phpDocumentor default, such as `101 + 5`. phpDocumentor prints
//! the source text, so the value PHP computes is worked out here, with `*` binding tighter than
//! `+` and `-`, which are left associative.

/// The value of a chain of decimal integers joined by `+`, `-` and `*`, or `None` for anything
/// else.
pub(crate) fn int_expr(src: &str) -> Option<i64> {
    let (first, rest) = tokens(src)?;
    if rest.is_empty() {
        return None;
    }
    let mut sum: i64 = 0;
    let mut sign: i64 = 1;
    let mut term = first;
    for (op, n) in rest {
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

/// Splits the text into its first number and the (operator, number) pairs after it. Whitespace is
/// free, and any other character, or two numbers in a row, makes the text not an expression.
fn tokens(src: &str) -> Option<(i64, Vec<(char, i64)>)> {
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
    let mut pairs = vec![];
    while let Some(op) = it.next() {
        let (Err(op), Some(Ok(n))) = (op, it.next()) else {
            return None;
        };
        pairs.push((op, n));
    }
    Some((first, pairs))
}
