//! PHP source text of the literal values: defaults, constant values and property defaults.

use crate::languages::php::input::Literal;

impl Literal {
    /// The value as PHP source text, as a default or a constant value is shown.
    pub(crate) fn render(&self) -> String {
        match self {
            Literal::Null => "null".into(),
            Literal::Bool(b) => b.to_string(),
            Literal::Int(n) => n.to_string(),
            Literal::Float(f) => float_text(*f),
            Literal::Str(s) => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        }
    }
}

/// A finite float as serde_json writes it (`1.0`, `1e+16`, `1000000000000000.0`). The text is
/// taken from serde_json's number writer so it stays byte-identical: a hand-written
/// shortest-digits layout differs from it on some 17-digit values.
fn float_text(f: f64) -> String {
    serde_json::Number::from_f64(f).map_or_else(|| "null".into(), |n| n.to_string())
}

#[cfg(test)]
#[path = "literal.test.rs"]
mod tests;
