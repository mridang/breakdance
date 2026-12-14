//! The Ruby kind rule: a public class that becomes a module, or a module that becomes a class.

use super::prelude::*;

/// Catches a public class that becomes a module, or a module that becomes a class.
///
/// Example: old `class Client`, new `module Client` reports `public Class Client became a Mixin`.
///
/// It breaks users because `Client.new` and subclassing stop working, and `include` stops working
/// when a class is used as a module. Exceptions: private namespaces are skipped, and only class and
/// module kinds are compared.
pub(crate) struct ObjectKindChanged;

impl Compare for ObjectKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "public {kind} {symbol} became a {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).hits(|pair| {
            let (from, to) = (pair.old.namespace_kind()?, pair.new.namespace_kind()?);
            let changed = from != to && !pair.old.is_private();
            changed.then(|| {
                RubyChange::hit(pair)
                    .with("to", to.as_str())
                    .change(from.as_str(), to.as_str())
            })
        })
    }
}
