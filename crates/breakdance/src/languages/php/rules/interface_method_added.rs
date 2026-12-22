//! The PHP rule INTERFACE_METHOD_ADDED: An interface or abstract class declares a method it did not
//! declare before.

use super::prelude::*;

/// An interface declares a method that it did not declare before, or an abstract class declares a
/// new abstract method.
///
/// Example: `interface Store {}` becomes `interface Store { public function flush(); }`, or
/// `abstract class Base {}` becomes `abstract class Base { abstract public function flush(); }`.
///
/// Breaks every class that implements the interface or extends the abstract class without the new
/// method.
///
/// Exceptions: a concrete method added to a class is not reported, and neither are the methods of
/// an interface or abstract class the old snapshot does not declare as the same kind, since a new
/// type breaks no implementer. A class that was concrete before and is now abstract is reported by
/// CLASS_ABSTRACT_ADDED.
pub struct InterfaceMethodAdded;

impl Compare for InterfaceMethodAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_METHOD_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "method {symbol} was added to an interface or abstract class",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let abstract_class = |symbol: &Symbol| Self::abstract_class(symbol);
        let in_interface = |symbol: &Symbol| {
            change.head().parent_of(symbol).is_some_and(|owner| {
                let required = |owner: &Symbol| match owner.is_kind(SymbolKind::Interface) {
                    true => true,
                    false => abstract_class(owner),
                };
                required(owner)
                    && change.base().get(owner.qualified()).is_some_and(|old| {
                        old.is_kind(SymbolKind::Interface) == owner.is_kind(SymbolKind::Interface)
                            && required(old)
                    })
                    && (owner.is_kind(SymbolKind::Interface)
                        || symbol.has_modifier(Modifier::Abstract.as_str()))
            })
        };
        change
            .added_by_name()
            .into_iter()
            .filter(|symbol| symbol.is_kind(SymbolKind::Method) && in_interface(symbol))
            .map(|symbol| Hit::about(symbol, "added".to_string()).unlocated())
            .collect()
    }
}

impl InterfaceMethodAdded {
    /// Whether the symbol is an abstract class.
    fn abstract_class(symbol: &Symbol) -> bool {
        symbol.is_kind(SymbolKind::Class) && symbol.has_modifier(Modifier::Abstract.as_str())
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "interface_method_added.test.rs"]
mod tests;
