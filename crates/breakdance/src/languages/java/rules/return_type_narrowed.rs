//! The RETURN_TYPE_NARROWED review rule, one of the Java rules over the IR.

use super::facts::compat;
use super::prelude::*;
use crate::ir::taxonomy::Impact;

/// Catches a public or protected method of a public class whose result became another class type
/// that the page does not show to be a subtype of the old one.
/// Example: `public Foo find()` becomes `public FooImpl find()`, where `FooImpl` comes from a
/// library whose hierarchy the page does not carry.
/// It is for review because a narrower result keeps every caller's source working, but code that
/// was compiled against the old result no longer links, and the page cannot show whether the new
/// type is narrower.
/// Exceptions: a result the page shows to be a subtype, a result that is plainly another type,
/// which RETURN_TYPE_CHANGED reports, and methods of a non-public container.
pub struct ReturnTypeNarrowed;

impl Compare for ReturnTypeNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_NARROWED",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "{kind} {symbol} changed return type to one that may be a subtype",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Method],
            |pair| match (pair.old.returns(), pair.new.returns()) {
                (Some(a), Some(b)) => {
                    a != b
                        && !compat::return_compatible(change, pair, a, b)
                        && compat::return_unproven(change, a, b)
                }
                _ => false,
            },
            |hit, pair| {
                hit.change(
                    pair.old.returns().unwrap_or("(none)"),
                    pair.new.returns().unwrap_or("(none)"),
                )
                .impact(Impact::Behavior)
            },
        )
    }
}
