//! RETURN_TYPE_CHANGED: Griffe reports only a return annotation that disappears. A changed one is
//! reported here as well. A return may only narrow safely, so the narrowing exception is the
//! reverse of the widening exception the parameter type rule makes.

use super::prelude::*;

/// Catches a return annotation that disappears, or that changes to a different type text.
/// Old: `def f() -> int`; new: `def f()`, or `def f() -> str`.
/// Code that uses the result as the old type no longer type-checks.
/// Exceptions: a member that changes kind, such as a property that becomes a method, which the
/// kind change reports; narrowing the old annotation from `T | None` or `Optional[T]` to `T`, or to a subclass of it such
/// as `int` to `bool`, since every
/// value the new annotation returns the old one returned too. Widening to `| None` is reported,
/// because callers that use the result as the old type break on `None`. An annotation present on
/// one side only is reported only when it disappears. Narrowing `Any` or `object` to a concrete type,
/// and a collection to a subtype with the same type arguments, such as `Sequence[int]` to
/// `List[int]`, are not reported; the reverse is. A name that is an alias of the old type, such as
/// `IntAlias` after `IntAlias = int`, is the old type.
pub struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "return type of {symbol} changed: {detail}",
    };

    fn hits(whole: &Change) -> Vec<Hit> {
        PyChange::of(whole).hits(MemberPair::is_function, |pair| {
            if pair.old.source_kind() != pair.new.source_kind() {
                return vec![];
            }
            match (pair.old.returns(), pair.new.returns()) {
                (Some(old), None) => {
                    vec![Hit::about(pair.new, format!("{old} -> (none)")).change(old, "(none)")]
                }
                (Some(old), Some(new)) => {
                    let lineage = Lineage::of(whole, pair.old, pair.new);
                    let (seen_old, seen_new) = lineage.seen(old, new);
                    Annotation::between(&seen_old, &seen_new)
                        .filter(|change| !change.narrows())
                        .filter(|change| !change.narrows_from_any())
                        .filter(|change| !change.narrows_collection())
                        .filter(|change| !change.narrows_to_subclass(&lineage))
                        .map_or_else(Vec::new, |_| {
                            vec![Hit::about(pair.new, format!("{old} -> {new}")).change(old, new)]
                        })
                }
                (None, _) => vec![],
            }
        })
    }
}
