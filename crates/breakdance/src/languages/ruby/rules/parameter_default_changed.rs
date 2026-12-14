//! The Ruby default rule: an optional parameter whose default value changes, reported as breaking.

use super::prelude::*;

/// Catches an optional parameter whose default value changes.
///
/// Example: old `def run(retries: 3)`, new `def run(retries: 5)` reports `parameter retries default
/// changed from 3 to 5`.
///
/// It breaks users because omitted arguments now mean something else, and calls that relied on the
/// old value behave differently without a compile error. Exceptions: required parameters, defaults
/// that are the same on both sides, and defaults that differ only in spacing outside string
/// literals, such as `[1, 2]` and `[1,2]`, are not reported.
pub(crate) struct ParameterDefaultChanged;

/// The written default with the spacing outside string literals removed, so two spellings of one
/// expression compare equal. Text inside a quoted literal is kept as written.
fn spacing_free(text: &str) -> String {
    let mut quote = None;
    let mut out = String::new();
    for c in text.chars() {
        match quote {
            Some(q) => {
                out.push(c);
                if c == q {
                    quote = None;
                }
            }
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                out.push(c);
            }
            None if c.is_whitespace() => {}
            None => out.push(c),
        }
    }
    out
}

impl Compare for ParameterDefaultChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DEFAULT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::DefaultChanged],
        message: "public {kind} {symbol} parameter {param} default changed from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).callable_hits(|pair| {
            let optional = pair.same_named().into_iter().filter(|(o, n)| {
                o.is_optional()
                    && n.is_optional()
                    && o.default_text().map(spacing_free) != n.default_text().map(spacing_free)
            });
            optional.map(move |(o, n)| {
                let (from, to) = (o.default_text(), n.default_text());
                RubyChange::transition(pair, from.unwrap_or("none"), to.unwrap_or("none"))
                    .with("param", o.name())
                    .parameter(o.name())
                    .change(from.unwrap_or("(none)"), to.unwrap_or("(none)"))
            })
        })
    }
}
