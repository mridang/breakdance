//! The PHP rule INTERFACE_METHOD_ADDED: An interface declares a method it did not declare before.

use super::prelude::*;

/// An interface declares a method that it did not declare before.
///
/// Example: `interface Store {}` becomes `interface Store { public function flush(); }`.
///
/// Breaks every class that implements the interface without the new method.
///
/// Exceptions: only methods of interfaces are checked; class methods are not.
pub struct InterfaceMethodAdded;

impl Compare for InterfaceMethodAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_METHOD_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        message: "method {symbol} was added to an interface",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let in_interface = |symbol: &Symbol| {
            change
                .new()
                .parent_of(symbol)
                .is_some_and(|owner| owner.is_kind(SymbolKind::Interface))
        };
        change
            .added_by_name()
            .into_iter()
            .filter(|symbol| symbol.is_kind(SymbolKind::Method) && in_interface(symbol))
            .map(|symbol| Hit::about(symbol, "added".to_string()).unlocated())
            .collect()
    }
}
