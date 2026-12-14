//! The Dart rule that a shared member of a class becomes abstract.

use super::prelude::*;

/// MEMBER_BECAME_ABSTRACT catches a shared member of a class that gains `abstract`, so every
/// subclass must now implement it.
///
/// Example: `class Cache { void load() {} }` becomes `abstract class Cache { void load(); }`. A
/// class that extends `Cache` without a `load` stops compiling.
///
/// It breaks users because each subclass outside the package has to implement the member. A class
/// that becomes abstract as a whole is CLASS_ABSTRACT_ADDED, not this rule.
pub struct MemberBecameAbstract;

impl Compare for MemberBecameAbstract {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_BECAME_ABSTRACT",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became abstract",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).facts_of(|pair| {
            let member = pair.new.parent().is_some();
            (member && pair.gained_modifier("abstract"))
                .then(|| Hit::about(pair.new, "abstract".to_string()).modifier("abstract"))
        })
    }
}
