//! The OBJECT_DECLARATION_REMOVED rule: a public Go object is gone from the new snapshot.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// Breaking rule: a public object that the old snapshot declares is no longer declared.
///
/// It catches every public symbol of the old snapshot whose qualified name the new snapshot does
/// not declare at all. Symbols that are still declared but became private are not reported here.
///
/// Example: the old snapshot has a public function `New` and the new snapshot does not. The rule
/// reports `public function example.com/lib.New was removed`.
///
/// It breaks users because any caller of the removed object stops compiling.
///
/// Exceptions: a symbol that is still declared under the same name is not removed, whatever its
/// kind, a non-public symbol is never reported, and a member of a type that is now an alias is not
/// reported when the type it aliases declares a member of the same name, a member of a container
/// that was removed too is reported once, on the container, and a method of an interface that has
/// the method now through an interface it embeds is not reported.
pub struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .base()
            .public_symbols()
            .filter(|symbol| !change.head().declares(symbol.qualified()))
            .filter(|symbol| !carried_by_alias(change, symbol))
            .filter(|symbol| !carried_by_embedding(change, symbol))
            .filter(|symbol| !inside_removed(change, symbol))
            .map(|symbol| Hit::about(symbol, String::new()))
            .collect()
    }
}

/// Whether the symbol belongs to a container that is gone too, such as the method of a removed
/// interface or the function of a removed package. Removing the container is one change, reported
/// on the container.
pub(crate) fn inside_removed(change: &Change, symbol: &Symbol) -> bool {
    symbol.parent().is_some_and(|parent| {
        change.base().get(parent).is_some() && !change.head().declares(parent)
    })
}

/// Whether the symbol is a method of an interface that still has it, now through an interface it
/// embeds. Writing `Read()` and `Close()` out or embedding the interfaces that have them gives the
/// interface the same methods, so nothing that used the method stops working.
pub(crate) fn carried_by_embedding(change: &Change, symbol: &Symbol) -> bool {
    let Some(parent) = symbol.parent().and_then(|name| change.head().get(name)) else {
        return false;
    };
    symbol.source_kind() == "method"
        && parent.is_interface()
        && change
            .head()
            .interface_methods(parent.qualified())
            .contains(symbol.name())
}

/// Whether the symbol is a member of a type that is now an alias of a type that declares the same
/// member, as the members of a type moved to another package are.
pub(crate) fn carried_by_alias(change: &Change, symbol: &Symbol) -> bool {
    let Some(parent) = symbol.parent().and_then(|name| change.head().get(name)) else {
        return false;
    };
    parent.source_kind() == "type_alias"
        && parent.has_modifier("alias")
        && change
            .head()
            .declares(&format!("{}.{}", parent.written_type(), symbol.name()))
}
