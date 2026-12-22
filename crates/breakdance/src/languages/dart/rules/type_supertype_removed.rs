//! The Dart rule that a shared type no longer declares a supertype it declared before.

use super::prelude::*;
use crate::ir::rules::core::change::SymbolPair;

/// A supertype the old snapshot declares for a public type that the new snapshot no longer
/// declares, matched by its written text.
///
/// Example: `class Cart extends Base` becomes `class Cart`. Code that relies on `Cart` being a
/// `Base` stops compiling. Adding a supertype is not reported, because it cannot break a caller.
/// The type an extension is on, or a mixin is constrained to, is read the same way: `extension
/// NumTools on num` becomes `on int`, and code that calls its members on a `double` stops
/// compiling. An `on` type that is replaced by one it is a subtype of is not reported, and neither is
/// a constraint a mixin drops, since every class that applied the mixin still can.
pub struct TypeSupertypeRemoved;

impl TypeSupertypeRemoved {
    /// Whether the text is the representation type of an extension type: its page lists that
    /// type among the implemented ones although the declaration never wrote it, so its change
    /// is the constructor's and the field's, not a supertype that went.
    fn is_representation(dart: &DartChange<'_>, pair: SymbolPair<'_>, text: &str) -> bool {
        let extension = DartChange::is_extension_type(pair.old);
        let constructor = dart.base().get(&format!("{}.new", pair.old.qualified()));
        extension
            && constructor
                .and_then(|c| c.params().first())
                .is_some_and(|param| param.written_type() == text)
    }
}

impl Compare for TypeSupertypeRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_SUPERTYPE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentRemoved],
        message: "public {symbol} no longer has the supertype {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let dart = DartChange::of(change);
        dart.facts_of(|pair| {
            let kept = |text: &String| {
                let after = pair.new.shape().supertypes();
                after.iter().any(|(_, t)| t == text)
            };
            pair.old
                .shape()
                .supertypes()
                .iter()
                .filter(|(relation, text)| {
                    !(relation.as_str() == "on"
                        && DartChange::on_relaxed(pair, text, dart.hierarchy()))
                })
                .map(|(_, text)| text)
                .filter(|text| !kept(text))
                .filter(|text| !Self::is_representation(&dart, pair, text))
                .map(|text| Hit::about(pair.new, text.clone()).before(text.clone()))
                .collect::<Vec<_>>()
        })
    }
}
