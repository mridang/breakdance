//! The failable-initializer rule: a public initializer starts to return an optional.

use super::prelude::*;

/// INITIALIZER_MADE_FAILABLE catches a public initializer that becomes failable.
///
/// Old: `public init()`. New: `public init?()`. A caller such as `let x = Widget()` now gets a
/// `Widget?`, so every use of `x` stops compiling until it is unwrapped.
///
/// It breaks users because the type of the call changes from the type to an optional of it.
/// Exceptions: an initializer that was already failable, or that stops being failable, is not
/// reported; one that changes from `init?` to `init!` keeps its optional result and is not
/// reported.
pub struct InitializerMadeFailable;

impl Compare for InitializerMadeFailable {
    const SPEC: RuleSpec = RuleSpec {
        id: "INITIALIZER_MADE_FAILABLE",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ReturnTypeChanged],
        message: "public {kind} {symbol} became failable",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed(|pair| {
            let initializer = pair.new.is_kind(SymbolKind::Constructor);
            let became = pair.old.failable().is_none() && pair.new.failable().is_some();
            let owner = pair.new.parent().and_then(|p| p.rsplit('.').next())?;
            (initializer && became).then(|| Hit::at(pair.new).change(owner, format!("{owner}?")))
        })
    }
}
