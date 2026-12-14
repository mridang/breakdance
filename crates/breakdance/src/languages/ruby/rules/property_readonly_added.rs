//! The Ruby property rule: a public property that becomes read-only.

use super::prelude::*;

/// Catches a public property that loses its writer and becomes read-only.
///
/// Example: old `attr_accessor :name`, new `attr_reader :name` reports `public Property Client#name
/// became read-only`.
///
/// It breaks users because assignments such as `client.name = value` raise `NoMethodError`.
/// Exceptions: a property that was already read-only, or that gains a writer, is not reported.
pub(crate) struct PropertyReadonlyAdded;

impl Compare for PropertyReadonlyAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_READONLY_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {kind} {symbol} became read-only",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).api_hits(|pair| {
            let properties =
                pair.old.is_kind(SymbolKind::Property) && pair.new.is_kind(SymbolKind::Property);
            let gained = !pair.old.is_readonly() && pair.new.is_readonly();
            (properties && gained).then(|| RubyChange::hit(pair).modifier("read-only"))
        })
    }
}
