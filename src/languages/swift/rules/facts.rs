//! Small tests on symbols and parameters that the Swift rules share: modifiers, kinds and matched
//! parameters.

use super::public::{Public, PublicParam};
use crate::ir::vocab::SymbolKind;

/// The parameters present on both sides under the same position and name.
pub(super) fn matched_params<'a>(
    before: &'a Public,
    after: &'a Public,
) -> Vec<(&'a PublicParam, &'a PublicParam)> {
    before
        .params
        .iter()
        .filter_map(|a| {
            after
                .params
                .iter()
                .find(|b| b.position == a.position && b.name == a.name)
                .map(|b| (a, b))
        })
        .collect()
}

/// Whether the new side gained a modifier word the old side did not have.
pub(super) fn gained(before: &Public, after: &Public, word: &str) -> bool {
    !before.modifiers.contains(word) && after.modifiers.contains(word)
}

/// Whether the symbol is a static member: `static`, or `class` for a type member.
pub(super) fn is_static(p: &Public) -> bool {
    p.modifiers.contains("static") || p.modifiers.contains("class")
}

/// Whether the parameter is passed by reference (`inout`) or out.
pub(super) fn by_reference(p: &PublicParam) -> bool {
    matches!(p.source_kind.as_str(), "by_ref" | "out")
}

/// Whether the symbol has the given IR kind.
pub(super) fn kind_is(p: &Public, kind: SymbolKind) -> bool {
    p.kind == kind.as_str()
}

/// Whether the symbol is a function, a method or a constructor.
pub(super) fn is_callable(p: &Public) -> bool {
    [
        SymbolKind::Function,
        SymbolKind::Method,
        SymbolKind::Constructor,
    ]
    .into_iter()
    .any(|kind| kind_is(p, kind))
}

/// Whether the old side was `open`, so that clients outside the module could subclass or
/// override it.
pub(super) fn was_open(before: &Public) -> bool {
    before.modifiers.contains("open")
}
