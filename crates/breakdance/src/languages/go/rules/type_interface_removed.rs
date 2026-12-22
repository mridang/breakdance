//! The TYPE_INTERFACE_REMOVED rule: a public type stopped implementing a public Go interface.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;
use std::collections::BTreeSet;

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
/// A type had the interface only when each method it has under a required name also has the
/// parameters and results the interface gives it, so a struct whose `Do()` meets an interface that
/// requires `Do(a int)` never implemented it and loses nothing.
///
/// Exceptions: an interface with no recorded methods is satisfied by every type, so it is never
/// lost, a type that still has every required method is not reported, and a type that never had
/// the methods of the interface with the signatures it requires is not reported. A type that
/// still has every method the interface required before is not reported either when the
/// interface gained a method: that is INTERFACE_METHOD_ADDED, and the type did not change.
pub struct TypeInterfaceRemoved;

impl TypeInterfaceRemoved {
    /// The methods an interface requires: its own and those of every interface it embeds that the
    /// side declares, through any depth.
    fn required<'a>(side: &'a Side, interface: &str) -> Vec<&'a Symbol> {
        let mut seen = BTreeSet::new();
        let mut methods = Vec::new();
        let mut frontier = vec![interface.to_string()];
        while let Some(name) = frontier.pop() {
            if !seen.insert(name.clone()) {
                continue;
            }
            methods.extend(
                side.children(&name)
                    .into_iter()
                    .filter(|m| m.source_kind() == "method"),
            );
            let embedded = side.get(&name).map(|s| s.shape().supertype_names());
            frontier.extend(
                embedded
                    .into_iter()
                    .flatten()
                    .filter(|e| side.get(e).is_some_and(Symbol::is_interface))
                    .cloned(),
            );
        }
        methods
    }

    /// Whether the type has every method the interface requires with the signature it gives it.
    /// A method the type has by another path than its own, such as one it gets from a type it
    /// embeds, shows no signature of its own, so it counts by its name.
    fn implemented(side: &Side, t: &str, interface: &str) -> bool {
        let own = side.children(t);
        Self::required(side, interface).into_iter().all(|wanted| {
            let found = own
                .iter()
                .find(|m| m.source_kind() == "method" && m.name() == wanted.name());
            found.is_none_or(|have| Self::same_signature(wanted, have))
        })
    }

    /// Whether the type still has every method the interface required in the old snapshot. An
    /// interface that gained a method asks more of every type, but a type that kept what the
    /// interface used to ask lost nothing: the added method is reported on the interface.
    fn keeps_old_methods(change: &Change, t: &str, interface: &str) -> bool {
        let wanted = change.base().interface_methods(interface);
        wanted.iter().all(|name| change.head().has_method(t, name))
    }

    /// Whether two methods take the same parameters, pass them the same way, and return the same
    /// type, whatever the parameters are called. A generic method is read by its name, because the
    /// names of its type parameters are the ones of its own type.
    fn same_signature(wanted: &Symbol, have: &Symbol) -> bool {
        let generic = |m: &Symbol| {
            m.shape()
                .attribute("ext.recv")
                .is_some_and(|r| r.contains('['))
        };
        let shape = |m: &Symbol| {
            let params = m.params().iter();
            let params = params.map(|p| (p.written_type().to_string(), p.kind().to_string()));
            (params.collect::<Vec<_>>(), m.returns().map(String::from))
        };
        generic(wanted) || generic(have) || shape(wanted) == shape(have)
    }
}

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
                        change.base().implements(t, i)
                            && Self::implemented(change.base(), t, i)
                            && !change.head().implements(t, i)
                            && !Self::keeps_old_methods(change, t, i)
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
