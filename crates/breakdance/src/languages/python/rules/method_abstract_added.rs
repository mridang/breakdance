//! METHOD_ABSTRACT_ADDED: a concrete method of an ABC or a Protocol gains `@abstractmethod`.

use super::prelude::*;

/// Catches a concrete public method of an abstract base class or a Protocol that gains
/// `@abstractmethod`.
/// Old: `class Base(ABC)` with `def m(self)`; new: the same with `@abstractmethod def m(self)`.
/// Every subclass that does not override `m` can no longer be instantiated, and a Protocol's
/// implementers must now define it.
/// Exceptions: a method already abstract, and a class that is neither an ABC nor a Protocol, where
/// the decorator has no effect on instantiation.
pub struct MethodAbstractAdded;

impl Compare for MethodAbstractAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_ABSTRACT_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "method {symbol} became abstract: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let py = PyChange::of(change);
        py.pairs()
            .into_iter()
            .filter(|pair| pair.is_function() && py.in_class(pair))
            .filter(|pair| !pair.old.has_modifier("abstract") && pair.new.has_modifier("abstract"))
            .filter_map(|pair| {
                let owner = change.base().parent_of(pair.old)?;
                let container = Container::of(owner)?;
                Some(Hit::about(pair.new, container.detail(owner.qualified())).modifier("abstract"))
            })
            .collect()
    }
}
