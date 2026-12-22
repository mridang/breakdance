//! The TYPE_INTERFACE_REMOVED rule: a public type stopped implementing a public Go interface.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Breaking rule: a public struct or type alias that satisfied a public interface in the old
/// snapshot no longer satisfies it in the new one.
///
/// It catches each pair of a public defined type and a public interface where the type had every
/// method the interface requires before, and is missing one or more of them now. The finding
/// names the interface.
///
/// Example: `Store` used to implement `io.Closer` and no longer has `Close`. The rule reports
/// `public example.com/lib.Store no longer implements io.Closer`.
///
/// It breaks users because code that passes a `Store` where the interface is expected no longer
/// compiles.
///
/// Exceptions: an interface with no recorded methods is satisfied by every type, so it is never
/// lost, and a type that still has every required method is not reported.
pub struct TypeInterfaceRemoved;

impl Compare for TypeInterfaceRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_INTERFACE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentRemoved],
        message: "public {symbol} no longer implements {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let pairs = change.public_pairs();
        let interfaces: Vec<_> = pairs
            .iter()
            .filter(|pair| pair.old.is_interface())
            .map(|pair| pair.old)
            .collect();
        pairs
            .iter()
            .filter(|pair| pair.old.is_type_definition())
            .flat_map(|pair| {
                interfaces
                    .iter()
                    .filter(|interface| {
                        let (t, i) = (pair.old.qualified(), interface.qualified());
                        change.old().implements(t, i) && !change.new().implements(t, i)
                    })
                    .map(|interface| {
                        Hit::about(pair.old, interface.qualified().to_string())
                            .before(interface.qualified())
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "type_interface_removed.test.rs"]
mod tests;
