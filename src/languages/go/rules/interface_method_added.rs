//! The INTERFACE_METHOD_ADDED rule: a public Go interface gained an exported method.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;

/// Breaking rule: a public interface has an exported method in the new snapshot that it did not
/// have before.
///
/// It catches each exported method name of a public interface that is absent from the old
/// interface's method set. Unexported method names are ignored, because other packages cannot
/// implement them.
///
/// Example: `Reader` gained `Flush`. The rule reports `public example.com/lib.Reader gained method
/// Flush`.
///
/// It breaks users because every existing type that implements the interface no longer satisfies
/// it until it adds the new method.
///
/// Exceptions: a method that was already present is not reported, an unexported method is never
/// reported, and an interface that declares unexported methods in the old snapshot is not reported,
/// because no other package can implement it.
pub struct InterfaceMethodAdded;

impl Compare for InterfaceMethodAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_METHOD_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        message: "public {symbol} gained method {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_interface() && pair.new.is_interface())
            .filter(|pair| !pair.old.has_modifier("sealed"))
            .filter_map(|pair| {
                change
                    .new()
                    .methods_of(pair.new.qualified())
                    .map(|after| (pair, after))
            })
            .flat_map(|(pair, after)| {
                after
                    .iter()
                    .filter(|name| {
                        name.starts_with(char::is_uppercase)
                            && !change.old().has_method(pair.old.qualified(), name)
                    })
                    .map(|name| Hit::about(pair.new, name.clone()))
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "interface_method_added.test.rs"]
mod tests;
