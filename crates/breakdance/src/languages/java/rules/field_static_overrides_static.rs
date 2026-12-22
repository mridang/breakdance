//! The FIELD_STATIC_AND_OVERRIDES_STATIC breakage rule, one of the Java rules over the IR.

use super::prelude::*;
use crate::ir::rules::core::symbol::Symbol;

/// Catches a public or protected static field that a public class gains while a superclass
/// already has a static field of the same name and type.
/// Example: `class Sub extends Base` gains `public static int N` while `Base` has `public static
/// int N`.
/// It breaks users because `Sub.N` no longer reads the superclass field they relied on.
/// Exceptions: fields the class already had, superclass fields that are new or not static, and
/// superclass types that are interfaces, which japicmp does not check.
pub struct FieldStaticOverridesStatic;

impl Compare for FieldStaticOverridesStatic {
    const SPEC: RuleSpec = RuleSpec {
        id: "FIELD_STATIC_AND_OVERRIDES_STATIC",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::MemberMadeAmbiguous],
        message: "{kind} {symbol} hides a static field of a superclass",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let found = change
            .head()
            .symbols()
            .iter()
            .filter(|now| Self::hides_superclass_static(change, now));
        change.report(found.collect())
    }
}

impl FieldStaticOverridesStatic {
    /// Whether `now` is a static field that `change` adds to a public class, and whose name a
    /// superclass of that class declares as a static field of the same type on both sides.
    fn hides_superclass_static(change: &Change, now: &Symbol) -> bool {
        let Some(container) = now.parent() else {
            return false;
        };
        now.is_any(&FIELDS)
            && now.has_modifier("static")
            && now.is_exposed()
            && change.head().is_public(container)
            && change.base().get(now.qualified()).is_none()
            && change
                .head()
                .ancestors(container)
                .iter()
                .filter_map(|ancestor| change.head().get(ancestor))
                .filter(|base| base.is_kind(SymbolKind::Class))
                .any(|base| Self::shares_static_field(change, base, now))
    }

    /// Whether `base` declares a static field named like `now` of the same type on the new side,
    /// and whether the old side declared a field of that name in `base` too.
    fn shares_static_field(change: &Change, base: &Symbol, now: &Symbol) -> bool {
        let name = now.name();
        let inherited = change
            .head()
            .children(base.qualified())
            .into_iter()
            .find(|field| field.name() == name && field.is_any(&FIELDS));
        let kept = change
            .base()
            .children(base.qualified())
            .into_iter()
            .any(|field| field.name() == name);
        kept && inherited.is_some_and(|field| {
            field.has_modifier("static") && field.type_text() == now.type_text()
        })
    }
}
