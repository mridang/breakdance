//! How the complete comparison reads TypeScript: members are paired by path, and the field changes
//! that the named rules already allow are safe here too, so the two never disagree.

use super::facts::change::TypeScriptChange;
use super::facts::group::Group;
use super::facts::member::{Member, Passing};
use super::facts::pair::TypeScriptPair;
use super::facts::type_text::TypeText;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::type_param::TypeParam;
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// The TypeScript coverage of the complete comparison.
pub(crate) struct TypeScriptCoverage;

impl Coverage for TypeScriptCoverage {
    /// Members are paired by path, `parent.name`, as the named rules pair them.
    fn pairs(change: &Change) -> Vec<SymbolPair<'_>> {
        change.paired()
    }

    /// The qualified name, and the path the named TypeScript rules report a member under.
    fn names(symbol: &Symbol) -> Vec<String> {
        let path = symbol.path();
        let shown = path.strip_prefix('.').unwrap_or(&path).to_string();
        vec![symbol.qualified().to_string(), shown]
    }

    /// A public member is removed when nothing sits at its path in the new snapshot, so a changed
    /// signature (a different qualified name) is not a removal.
    fn removed(change: &Change) -> Vec<&Symbol> {
        change.removed_members()
    }

    /// The generic safe changes, and the ones a named TypeScript rule allows: a return type that
    /// narrows (or a side with no return type), a parameter type that widens, a value or type
    /// recorded on one side only, a kind change within one group, and a dropped base that a
    /// listed base still covers.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        Generic::safe(field, pair)
            || match field.field() {
                Field::Returns => pair.changed_return().is_none(),
                Field::ParamType(at) => Self::widens(pair, *at),
                Field::Type => {
                    pair.both_are(Group::Interface)
                        || field.before().is_empty()
                        || field.after().is_empty()
                        || pair.changed_type(Symbol::type_text).is_none()
                }
                Field::Value => field.before().is_empty() || field.after().is_empty(),
                Field::Kind => pair.old.group() == pair.new.group(),
                Field::SupertypeRemoved => pair.dropped_bases().is_empty(),
                Field::TypeParams => Self::type_params_safe(pair),
                _ => false,
            }
    }
}

impl TypeScriptCoverage {
    /// Whether the type parameters change only in ways no caller breaks: a bound removed or loosened
    /// (the old bound is assignable to the new one) on one that keeps its default, a default gained
    /// by one that had none, a name changed since callers write only the arguments, and each type
    /// parameter added after them with a default.
    fn type_params_safe(pair: SymbolPair<'_>) -> bool {
        let (old, new) = (
            pair.old.shape().type_params(),
            pair.new.shape().type_params(),
        );
        let renames: std::collections::BTreeMap<String, String> = old
            .iter()
            .zip(new.iter())
            .map(|(before, after)| (before.name().to_string(), after.name().to_string()))
            .collect();
        let names: Vec<&str> = old.iter().map(|p| p.name()).collect();
        let swapped = old
            .iter()
            .zip(new.iter())
            .any(|(before, after)| after.name() != before.name() && names.contains(&after.name()));
        if swapped {
            return false;
        }
        let seen = |text: &str| TypeText::substitute(text, &renames);
        let aliases = pair.aliases();
        let kept = old.iter().zip(new.iter()).all(|(before, after)| {
            let bounds: Vec<String> = before.bounds().iter().map(|b| seen(b)).collect();
            let before_seen = TypeParam::new(after.name().to_string(), bounds.clone());
            let loosened = |bound: &String| {
                bounds.iter().any(|old| {
                    TypeText::new(old.as_str())
                        .assignable_with(&TypeText::new(bound.as_str()), &aliases)
                })
            };
            (!after.gained_bound_over(&before_seen) || after.bounds().iter().all(loosened))
                && (before.default().is_none()
                    || after.default() == before.default().map(seen).as_deref())
        });
        let added = new.get(old.len()..).unwrap_or_default();
        new.len() >= old.len() && kept && added.iter().all(|p| p.default().is_some())
    }

    /// Whether the parameter at `at` keeps its type, or its type only widens.
    fn widens(pair: SymbolPair<'_>, at: i64) -> bool {
        let aliases = pair.aliases();
        match (pair.old.parameter_at(at), pair.new.parameter_at(at)) {
            (Some(old), Some(new)) => !old.type_differs_from(new) || old.widens_to(new, &aliases),
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
