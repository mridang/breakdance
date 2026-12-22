//! The Dart rule that a shared writable field became a getter-only property.

use super::prelude::*;

/// A writable field that becomes a getter-only property, so code that assigns to it stops
/// compiling. A setter declared next to the getter, as its own `name=` symbol, keeps the property
/// writable. A final or const field was never writable and is not reported.
///
/// Example: `int count = 0;` becomes `int get count => _count;`. Any `obj.count = 1` stops
/// compiling.
pub struct FieldKindChanged;

impl Compare for FieldKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "FIELD_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public field {symbol} became a read-only property",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let dart = DartChange::of(change);
        dart.facts_of(|pair| {
            let setter = format!("{}=", pair.new.qualified());
            let read_only = pair.old.is_kind(SymbolKind::Field)
                && pair.new.is_kind(SymbolKind::Property)
                && !pair.old.has_modifier("final")
                && !pair.old.has_modifier("const")
                && !pair.new.has_modifier("set")
                && !dart.head().declares(&setter);
            read_only.then(|| {
                Hit::about(pair.new, "field -> read-only property".to_string())
                    .modifier("read-only")
            })
        })
    }
}
