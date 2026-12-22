//! The Python reading of the complete comparison: a parameter's passing and a return type are
//! judged the way the named rules judge them, so a change they allow is not reported a second time
//! here.

use super::facts::{Annotation, Lineage, ParamChange, PyChange, TypeVarText};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::{Coverage, Generic};
use crate::ir::vocab::SymbolKind;

/// The Python coverage of the complete comparison. It pairs symbols by qualified name, as every
/// language does, and leaves the other changes to the generic safe rules.
pub(crate) struct Python;

impl Coverage for Python {
    /// The public pairs, except those both sides of which a package only re-exports, such as a
    /// class and its members: the module that defines them reports their changes, so the package
    /// must not report them a second time.
    fn pairs(change: &Change) -> Vec<SymbolPair<'_>> {
        change
            .public_pairs_by_name()
            .into_iter()
            .filter(|pair| {
                !(PyChange::reexported(change.base(), pair.old)
                    && PyChange::reexported(change.head(), pair.new))
            })
            .collect()
    }

    /// The removed public symbols, except the members of a class that both sides only re-export,
    /// which the module that defines the class reports. A name dropped from the package's own
    /// re-exports is still reported.
    fn removed(change: &Change) -> Vec<&Symbol> {
        change
            .unpublished_by_name()
            .into_iter()
            .filter(|symbol| !change.lost_with_parent(symbol))
            .filter(|symbol| {
                let owner = change.base().parent_of(symbol);
                let kept = owner.and_then(|owner| change.head().get(owner.qualified()));
                !owner.zip(kept).is_some_and(|(old, new)| {
                    PyChange::reexported(change.base(), old)
                        && PyChange::reexported(change.head(), new)
                })
            })
            .collect()
    }

    /// A type or return type that differs between a property and a method is part of the kind
    /// change, which is reported on its own, and so is the read-only a method gains by becoming a
    /// property. An overload that is added keeps every call that worked, so only a removed one is reported.
    /// A change in how a parameter is passed is safe when the kind rules of PARAMETER_KIND_CHANGED
    /// allow it and an optional parameter does not become required (PARAMETER_REQUIRED_CHANGED).
    /// Positional-only to `*args` is always safe, and positional or keyword-only to `*args` is safe
    /// once a `**kwargs` sits beside it, so those are not reported here. A field that gains a
    /// default value where it had none is safe: the default makes the field optional to set.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ParamPassing(at) => {
                ParamChange::new(pair.old.params(), pair.new.params()).passing_safe_at(*at)
            }
            Field::Returns | Field::Type if pair.source_kind_changed() => true,
            Field::Type if field.before().is_empty() => true,
            Field::ModifierAdded if pair.source_kind_changed() && field.after() == "readonly" => {
                true
            }
            Field::ModifierAdded if field.after().starts_with("overload ") => true,
            Field::Returns => Self::returns_safe(pair),
            Field::Value => field.before().is_empty() && pair.new.is_kind(SymbolKind::Field),
            Field::ParamType(at) => Self::param_widened(pair, *at),
            _ => Generic::safe(field, pair),
        }
    }

    /// The change is safe when `safe` says so, or when it only moves along the classes the pages
    /// document: a return that narrows to a subclass, a parameter that widens to a superclass, and
    /// a base replaced by one of its subclasses.
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        if Self::safe(field, pair) {
            return true;
        }
        let lineage = Lineage::of(change, pair.old, pair.new);
        match field.field() {
            Field::Returns => match (pair.old.returns(), pair.new.returns()) {
                (Some(from), Some(to)) => {
                    let (from, to) = lineage.seen(from, to);
                    Annotation::between(&from, &to).is_none_or(|c| c.narrows_to_subclass(&lineage))
                }
                _ => false,
            },
            Field::ParamType(at) => {
                let at = usize::try_from(*at).unwrap_or(usize::MAX);
                match (
                    pair.old.params().get(at).and_then(|p| p.type_text()),
                    pair.new.params().get(at).and_then(|p| p.type_text()),
                ) {
                    (Some(from), Some(to)) => {
                        let (from, to) = lineage.seen(from, to);
                        Annotation::between(&from, &to)
                            .is_none_or(|c| c.widens_to_superclass(&lineage))
                    }
                    _ => false,
                }
            }
            _ if PyChange::kept_as_alias(change, pair.old, pair.new) => true,
            Field::Value => TypeVarText::loosened(field.before(), field.after(), &lineage),
            Field::SupertypeRemoved => field
                .before()
                .strip_prefix("extends ")
                .is_some_and(|base| lineage.kept(base)),
            _ => false,
        }
    }
}

impl Python {
    /// A parameter whose annotation widens to a union keeping the old members, or to `| None`, is
    /// safe, as PARAMETER_TYPE_CHANGED reads it. So is one that gains an annotation, which changes
    /// nothing a caller may pass.
    fn param_widened(pair: SymbolPair<'_>, at: i64) -> bool {
        let at = usize::try_from(at).unwrap_or(usize::MAX);
        match (
            pair.old.params().get(at).and_then(|p| p.type_text()),
            pair.new.params().get(at).and_then(|p| p.type_text()),
        ) {
            (Some(from), Some(to)) => Annotation::between(from, to).is_none_or(|c| {
                c.widens() || c.widens_union() || c.widens_to_any() || c.widens_collection()
            }),
            (None, Some(_)) => true,
            _ => false,
        }
    }

    /// A return annotation that appears where there was none is safe, and so is one that narrows,
    /// as RETURN_TYPE_CHANGED reads them. Only a disappearing or widening annotation is not.
    fn returns_safe(pair: SymbolPair<'_>) -> bool {
        match (pair.old.returns(), pair.new.returns()) {
            (Some(old), Some(new)) => Annotation::between(old, new)
                .is_none_or(|c| c.narrows() || c.narrows_from_any() || c.narrows_collection()),
            (None, _) => true,
            (Some(_), None) => false,
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
