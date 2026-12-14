//! The CLASS_REQUIREMENT_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public abstract class that gains an abstract method the old side did not have.
/// Example: `public abstract class Shape {}` gains `public abstract double area();`.
/// It breaks users because every existing subclass that does not define the method stops compiling.
/// Exceptions: classes that are not abstract, and methods the old side already declared.
pub struct ClassRequirementAdded;

impl Compare for ClassRequirementAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_REQUIREMENT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "{kind} {symbol} gained an abstract method that subclasses must implement",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.abstract_methods_added(SymbolKind::Class)
    }
}
