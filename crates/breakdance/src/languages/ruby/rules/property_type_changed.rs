//! The Ruby property type rule: a property whose declared type text changes.

use super::prelude::*;

/// Catches a property whose declared type text changes.
///
/// Example: RBS `attr_accessor name: String` becoming `attr_accessor name: Integer` reports `public
/// Property Client#name changed type from String to Integer`.
///
/// It breaks users because readers and writers of the property see a different type. Exceptions: a
/// property without a declared type on either side is not compared.
pub(crate) struct PropertyTypeChanged;

impl Compare for PropertyTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "public {kind} {symbol} changed type from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).api_hits(|pair| {
            let properties =
                pair.old.is_kind(SymbolKind::Property) && pair.new.is_kind(SymbolKind::Property);
            let (from, to) = (pair.old.type_text()?, pair.new.type_text()?);
            (properties && from != to).then(|| RubyChange::transition(pair, from, to))
        })
    }
}
