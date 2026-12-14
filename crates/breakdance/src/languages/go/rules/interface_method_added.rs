//! The INTERFACE_METHOD_ADDED rule: a public Go interface gained an exported method.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;
use std::collections::BTreeSet;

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
/// A method an interface gains through an interface it embeds counts as gained by the embedding
/// interface too, and an embedded interface the snapshot does not declare is not expanded.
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
        codes: &[Code::MemberRequirementAdded],
        message: "public {symbol} gained method {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_interface() && pair.new.is_interface())
            .filter(|pair| !pair.old.has_modifier("sealed"))
            .flat_map(|pair| {
                let before = method_set(change.old(), pair.old.qualified());
                method_set(change.new(), pair.new.qualified())
                    .into_iter()
                    .filter(move |name| {
                        name.starts_with(char::is_uppercase) && !before.contains(name)
                    })
                    .map(move |name| {
                        Hit::about(pair.new, name.clone()).member_named("method", name)
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

/// The method names of an interface: its own, and those of every interface it embeds that the
/// snapshot declares, through any depth. An embedded interface the snapshot does not declare adds
/// no names it can show, so it is left out.
fn method_set(side: &Side, interface: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut frontier = vec![interface.to_string()];
    while let Some(name) = frontier.pop() {
        if !seen.insert(name.clone()) {
            continue;
        }
        if let Some(own) = side.methods_of(&name) {
            found.extend(own.iter().cloned());
        }
        let Some(symbol) = side.get(&name) else {
            continue;
        };
        for embedded in symbol.shape().supertype_names() {
            if side.get(embedded).is_some_and(Symbol::is_interface) {
                frontier.push(embedded.clone());
            }
        }
    }
    found
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "interface_method_added.test.rs"]
mod tests;
