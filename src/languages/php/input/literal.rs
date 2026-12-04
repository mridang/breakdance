//! A literal value of a default or a constant, read from the page's source text.

use super::int_expr::IntExpr;

/// A literal value of a default or a constant, read from the page's source text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Literal {
    Null,
    Bool(bool),
    Int(i64),
    /// Always finite: the page's non-finite spellings are read as `Null`.
    Float(f64),
    Str(String),
}

impl Literal {
    /// Reads a default from the page: null, booleans, numbers and integer expressions, or else
    /// the source text. phpDocumentor writes the keywords with a leading namespace `\`, as
    /// `\null`. A non-finite float spelling (`inf`, `nan`) is read as null, as it cannot be
    /// written in JSON.
    pub(crate) fn from_source(src: &str) -> Literal {
        match src.trim_start_matches('\\') {
            "null" => Literal::Null,
            "true" => Literal::Bool(true),
            "false" => Literal::Bool(false),
            _ => src
                .parse::<i64>()
                .map(Literal::Int)
                .or_else(|_| {
                    src.parse::<f64>().map(|f| {
                        if f.is_finite() {
                            Literal::Float(f)
                        } else {
                            Literal::Null
                        }
                    })
                })
                .or_else(|_| {
                    IntExpr::parse(src)
                        .and_then(|e| e.value())
                        .map(Literal::Int)
                        .ok_or(())
                })
                .unwrap_or_else(|_| Literal::Str(src.to_string())),
        }
    }
}
