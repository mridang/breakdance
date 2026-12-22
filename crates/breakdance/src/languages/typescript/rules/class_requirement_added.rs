//! CLASS_REQUIREMENT_ADDED: an abstract member is added to an abstract class that is public on
//! both sides.

use super::prelude::*;
use std::collections::HashSet;

/// The qualified names of the abstract classes that are public API in one snapshot.
fn abstract_classes(side: &Side) -> HashSet<&str> {
    side.symbols()
        .iter()
        .filter(|c| {
            c.group() == Some(Group::Class) && c.has(Modifier::Abstract) && c.in_public_api()
        })
        .map(|c| c.qualified())
        .collect()
}

/// CLASS_REQUIREMENT_ADDED: an abstract member is added to an abstract class that is public on
/// both sides.
///
/// Example: old `export abstract class Plugin { run(): void; }`, new adds
/// `abstract describe(): string;`.
/// Why: every subclass that does not implement the new member stops compiling, which TypeScript
/// reports as TS2515.
/// Exceptions: a member that was already declared at its path, a class that was not abstract or
/// public before, and members that are not abstract.
pub struct ClassRequirementAdded;

impl Compare for ClassRequirementAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_REQUIREMENT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "{symbol} was added as an abstract member that subclasses must implement",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let (old, new) = (change.base(), change.head());
        let old_paths = Paths::of(old);
        let (old_abstract, new_abstract) = (abstract_classes(old), abstract_classes(new));
        let added = new.symbols().iter().filter(|m| {
            let container = m.container();
            m.has(Modifier::Abstract)
                && m.is_declared_public()
                && !container.is_empty()
                && !old_paths.has(container, m.name())
                && new_abstract.contains(container)
                && old_abstract.contains(container)
        });
        Hit::first_per_detail(added.map(|m| m.hit("")).collect())
    }
}
