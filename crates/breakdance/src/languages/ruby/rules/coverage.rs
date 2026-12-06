//! The Ruby reading of the complete comparison: a public member that a superclass still provides
//! is not a removal, the way OBJECT_DECLARATION_REMOVED reads it.

use super::facts::ruby_change::RubyChange;
use crate::ir::rules::core::Change;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::Coverage;

/// The Ruby coverage of the complete comparison. It pairs symbols by qualified name, as the named
/// Ruby rules do, and leaves out a removed public symbol that the new snapshot still reaches
/// through an ancestor or the other scope, so a method moved to a superclass is not reported.
pub(crate) struct Ruby;

impl Coverage for Ruby {
    /// Every public symbol that is no longer public API, unless the new snapshot still reaches it.
    fn removed(change: &Change) -> Vec<&Symbol> {
        let ruby = RubyChange::of(change);
        change
            .unpublished_by_name()
            .into_iter()
            .filter(|symbol| !ruby.is_moved(symbol))
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
