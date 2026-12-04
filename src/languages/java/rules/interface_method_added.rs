//! The INTERFACE_METHOD_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public interface that gains an abstract method the old side did not have.
/// Example: `interface Store { void save(); }` gains `void delete();`.
/// It does not break existing callers, which still load and run, but every implementer must now
/// define the method, so it is reported for review.
/// Exceptions: default, static and private methods, which need no implementer, and interfaces that
/// were not public before.
pub struct InterfaceMethodAdded;

impl Compare for InterfaceMethodAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_METHOD_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        message: "{kind} {symbol} gained an abstract method that implementations must define",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.abstract_methods_added(SymbolKind::Interface)
    }
}
