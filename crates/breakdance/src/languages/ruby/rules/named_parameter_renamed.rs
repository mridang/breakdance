//! The Ruby rule that a keyword parameter is renamed.

use super::prelude::*;

/// NAMED_PARAMETER_RENAMED catches a keyword parameter that another one replaced in place (see
/// `SymbolPair::renamed_keywords`).
///
/// Example: old `def open(animate:)`, new `def open(smooth:)`. A call that passes `animate:` raises
/// `ArgumentError`.
///
/// It breaks users because keyword arguments bind by name. Exceptions: a keyword that is gone
/// without a replacement is a removal, and a new side that takes `**opts` still accepts the old
/// name.
pub(crate) struct NamedParameterRenamed;

impl Compare for NamedParameterRenamed {
    const SPEC: RuleSpec = RuleSpec {
        id: "NAMED_PARAMETER_RENAMED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterRenamed],
        message: "public {kind} {symbol} renamed keyword parameter {param}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).callable_hits(|pair| {
            pair.renamed().into_iter().map(move |(old, new)| {
                RubyChange::hit(pair)
                    .with("param", old.name())
                    .change(old.name(), new.name())
            })
        })
    }
}
