//! The Ruby superclass rule: a public class whose superclass changes or disappears.

use super::prelude::*;

/// Catches a public class whose superclass changes or is removed.
///
/// Example: old `class Client < Base`, new `class Client < Other` reports `changed its superclass
/// from Base to Other`.
///
/// It breaks users because inherited methods, constants and `is_a?` checks now come from a
/// different class. Exceptions: gaining a superclass where there was none, and an `Object`
/// superclass, are not reported, and neither is a new superclass that inherits from the old one,
/// such as `StandardError` replaced by `RuntimeError`, since the class is still the old one.
pub(crate) struct ClassSuperclassChanged;

impl Compare for ClassSuperclassChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_SUPERCLASS_CHANGED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentChanged, Code::ParentRemoved],
        message: "public {kind} {symbol} changed its superclass from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).hits(|pair| {
            let class = pair.old.is_kind(SymbolKind::Class);
            let before = pair.old.superclass().filter(|_| class)?;
            let after = pair.new.superclass();
            let to = after.as_deref().unwrap_or("none");
            let narrowed = after
                .as_deref()
                .is_some_and(|after| RubyChange::of(change).is_subclass_of(after, &before));
            if narrowed {
                return None;
            }
            (after.as_deref() != Some(before.as_str())).then(|| {
                if after.is_some() {
                    RubyChange::transition(pair, &before, to).code(Code::ParentChanged)
                } else {
                    RubyChange::hit(pair)
                        .code(Code::ParentRemoved)
                        .before(before)
                }
            })
        })
    }
}
