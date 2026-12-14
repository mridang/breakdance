//! The Ruby mixin rule: a public class or module that stops including or extending a module it
//! listed before.

use super::prelude::*;

/// The relations a class or module records for the modules it mixes in.
const MIXIN_RELATIONS: [&str; 2] = ["includes", "extends"];

/// Catches a public class or module that stops including or extending a module it included or
/// extended before.
///
/// Example: old `class Client` with `include Util`, new `class Client` without it reports `public
/// Class Client no longer includes Util`.
///
/// It breaks users because the methods and constants that came from the module are no longer found
/// on the class, and `is_a?` checks against the module fail. Exceptions: `extend` of the superclass
/// is `CLASS_SUPERCLASS_CHANGED`, and a module still listed by the class or by an ancestor of it is
/// not a removal, so moving an `include` up to the superclass is not reported.
pub(crate) struct MixinRemoved;

impl Compare for MixinRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "MIXIN_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentRemoved],
        message: "public {kind} {symbol} no longer {relation} {mixin}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).hits(|pair| {
            let superclass = pair.old.superclass();
            let mixins = pair.old.is_public().then(|| {
                pair.old
                    .shape()
                    .supertypes()
                    .iter()
                    .filter(|(relation, _)| MIXIN_RELATIONS.contains(&relation.as_str()))
                    .filter(|(relation, text)| {
                        relation != "extends" || superclass.as_deref() != Some(text.as_str())
                    })
                    .cloned()
                    .collect::<Vec<_>>()
            });
            mixins
                .unwrap_or_default()
                .into_iter()
                .filter(|(relation, text)| {
                    !RubyChange::of(change).lists_supertype(pair.new.qualified(), relation, text)
                })
                .map(|(relation, text)| {
                    RubyChange::hit(pair)
                        .before(&text)
                        .with("relation", relation)
                        .with("mixin", text)
                })
                .collect::<Vec<_>>()
        })
    }
}
