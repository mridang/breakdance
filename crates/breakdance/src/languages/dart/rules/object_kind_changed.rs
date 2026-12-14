//! The Dart rule that a shared type changed between class, mixin, enum and extension.

use super::prelude::*;

/// A type that changes between class, mixin, enum and extension under the same name. Code written
/// for the old kind stops compiling.
///
/// Example: `class Palette` becomes `enum Palette`. Code that calls `Palette()` stops compiling.
pub struct ObjectKindChanged;

impl ObjectKindChanged {
    /// The kinds that a type declaration can take here: class, mixin, enum and extension.
    const TYPES: [SymbolKind; 4] = [
        SymbolKind::Class,
        SymbolKind::Mixin,
        SymbolKind::Enum,
        SymbolKind::Extension,
    ];
}

impl Compare for ObjectKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "public {symbol} changed kind to {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).facts_of(|pair| {
            let is_type = |s: &Symbol| Self::TYPES.iter().any(|&kind| s.is_kind(kind));
            let (before, after) = (pair.old.display_kind(), pair.new.display_kind());
            let changed = before != after;
            (is_type(pair.old) && is_type(pair.new) && changed)
                .then(|| Hit::about(pair.new, after.clone()).change(before, after))
        })
    }
}
