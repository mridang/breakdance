//! The INTERFACE_METHOD_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public interface that gains an abstract method the old side did not have.
/// Example: `interface Store { void save(); }` gains `void delete();`.
/// Callers still compile and run, but every implementer outside the package's control stops
/// compiling until it defines the method, and a class compiled against the old interface fails
/// at run time if it never implemented the new one, so it is breaking.
/// Exceptions: default, static and private methods, which need no implementer, and interfaces that
/// were not public before.
pub struct InterfaceMethodAdded;

impl Compare for InterfaceMethodAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_METHOD_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "{kind} {symbol} gained an abstract method that implementations must define",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.abstract_methods_added(SymbolKind::Interface)
    }
}
