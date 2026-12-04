//! Review rules for a symbol whose declared type or return type changes.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::{common, text_or_none};
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Flags a field or property whose declared type text changes.
///
/// Old: `public int Count { get; }`. New: `public long Count { get; }`.
///
/// Why it needs review: a widened type can be harmless while a narrowed or unrelated type breaks
/// every caller, and the rule cannot tell which.
///
/// Exceptions: symbols whose type text is the same on both sides.
pub(crate) struct TypeChanged;

impl Spec for TypeChanged {
    const ID: &'static str = "TYPE_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} changed type from {old} to {new}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| o.ty != n.ty)
            .map(|(o, n)| {
                n.hit(vec![
                    ("old", text_or_none(&o.ty)),
                    ("new", text_or_none(&n.ty)),
                ])
            })
            .collect()
    }
}

/// Flags a method whose return type changes.
///
/// Old: `public int Count()`. New: `public long Count()`.
///
/// Why it needs review: callers that assign the result to the old type stop compiling, while
/// callers that only pass it on may be unaffected.
///
/// Exceptions: symbols whose signature is the same on both sides, and a symbol that gains a
/// signature, which is not a return change.
pub(crate) struct ReturnTypeChanged;

impl Spec for ReturnTypeChanged {
    const ID: &'static str = "RETURN_TYPE_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} changed return type from {old} to {new}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            if let (Some(before), Some(after)) = (&o.signature, &n.signature)
                && before != after
            {
                out.push(n.hit(vec![
                    ("old", text_or_none(before)),
                    ("new", text_or_none(after)),
                ]));
            }
        }
        out
    }
}
