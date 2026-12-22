//! The Java reading of the complete comparison: how a removed member is told apart from one the
//! class still inherits, the way the named member rules tell them apart.

use super::class_final_added::ClassFinalAdded;
use super::facts::compat;
use super::facts::inheritance::Inheritance;
use super::facts::member::Member;
use super::type_supertype_removed::TypeSupertypeRemoved;
use crate::ir::rules::core::Change;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::{Coverage, Generic};
use crate::ir::vocab::SymbolKind;

/// The Java coverage of the complete comparison. It pairs symbols by qualified name, as every
/// language does, and counts a public symbol as removed only when its class no longer has it, so a
/// member the class still inherits is not a removal (JLS 13.4, as the named member rules read it).
pub(crate) struct Java;

impl Java {
    /// Whether the new side still gives the class of the removed symbol an exposed member with the
    /// same signature, declared or inherited. A subclass that drops its override still inherits
    /// the superclass method, and an interface that gets a method pulled up still has it.
    fn still_inherited(change: &Change, symbol: &Symbol) -> bool {
        if symbol.is_kind(SymbolKind::Method)
            && (compat::is_object_method(symbol.signature())
                || compat::call_still_resolves(change, symbol))
        {
            return true;
        }
        // A record component is listed as a property and again as its accessor method, which is
        // the row that reports the loss.
        if symbol.is_kind(SymbolKind::Property) {
            let accessor = format!("{}()", symbol.qualified());
            if change.base().get(&accessor).is_some() {
                return true;
            }
        }
        symbol.parent().is_some_and(|parent| {
            change
                .head()
                .members(parent)
                .into_iter()
                .any(|member| member.signature() == symbol.signature() && member.is_exposed())
        })
    }
}

impl Java {
    /// Whether the modifier word changes no signature a caller can see: `transient` or `volatile`.
    fn serialization_or_memory_only(word: &str) -> bool {
        matches!(word, "transient" | "volatile")
    }

    /// Whether the type change is the one of a record component that has an accessor: the
    /// accessor's own result change says it, so the property does not say it again.
    fn component_type(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        matches!(field.field(), Field::Type)
            && pair.old.is_kind(SymbolKind::Property)
            && change
                .base()
                .get(&format!("{}()", pair.old.qualified()))
                .is_some()
            && change
                .head()
                .get(&format!("{}()", pair.new.qualified()))
                .is_some()
    }

    /// Whether the parameter at `at` was an array and is now the varargs of the same type, passed
    /// the same way. Callers that pass an array still compile, and the erased descriptor is the
    /// same, so nothing that linked before stops linking.
    fn array_became_varargs(pair: SymbolPair<'_>, at: i64) -> bool {
        match (pair.old.parameter_at(at), pair.new.parameter_at(at)) {
            (Some(old), Some(new)) => {
                old.kind() == "positional"
                    && new.kind() == "variadic"
                    && old.written_type() == new.written_type()
            }
            _ => false,
        }
    }
}

impl Coverage for Java {
    fn removed(change: &Change) -> Vec<&Symbol> {
        change
            .unpublished_by_name()
            .into_iter()
            .filter(|symbol| !Self::still_inherited(change, symbol))
            .collect()
    }

    /// `transient` only changes how instances are serialized, and `volatile` only how the field is
    /// read and written across threads; neither changes how callers compile or link (the JLS lists
    /// no compatibility rule for either), so adding or removing them is safe. A type parameter list that goes from none to some is safe
    /// too: the erasure is unchanged and existing raw uses still compile, with a warning. An
    /// abstract method that becomes `default` keeps every implementer compiling, and an array
    /// parameter that becomes varargs of the same type is safe for the same reason. The value of a
    /// field that is not a constant is never inlined, so that value may change. Every other
    /// difference is judged by the generic rules.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ModifierAdded | Field::ModifierRemoved
                if Self::serialization_or_memory_only(field.before())
                    || Self::serialization_or_memory_only(field.after()) =>
            {
                true
            }
            Field::ModifierAdded
                if field.after() == "default" && pair.old.has_modifier("abstract") =>
            {
                true
            }
            Field::TypeParams if field.before().is_empty() => true,
            Field::ParamPassing(at) if Self::array_became_varargs(pair, *at) => true,
            Field::Value if pair.old.is_kind(SymbolKind::Field) => true,
            // An annotation element that gains a default keeps every use of the annotation
            // working, and the uses that left it out now compile.
            Field::Value if pair.old.is_kind(SymbolKind::Method) && field.before().is_empty() => {
                true
            }
            // A field that becomes a constant did so by gaining `final` or `static`, which the
            // modifier change already says.
            Field::Kind
                if field.before() == "field"
                    && field.after() == "constant"
                    && (pair.gained_modifier("final") || pair.gained_modifier("static")) =>
            {
                true
            }
            _ => Generic::safe(field, pair),
        }
    }

    /// A removed supertype is safe when the new side still reaches it, through one of its new
    /// supertypes, as TYPE_SUPERTYPE_REMOVED judges it.
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        match field.field() {
            Field::SupertypeRemoved => {
                !TypeSupertypeRemoved::drops_a_supertype(change, pair.old)
                    && !compat::supertype_arguments_changed(change, pair, field.before())
            }
            // A class that no code outside it can extend, since the page documents no public or
            // protected constructor, loses nothing when it becomes final.
            Field::ModifierAdded
                if field.after() == "final"
                    && pair.old.is_kind(SymbolKind::Class)
                    && !ClassFinalAdded::extensible(change, pair.old) =>
            {
                true
            }
            Field::TypeParams if compat::generics_loosened(change, pair) => true,
            Field::ParamType(_) => {
                compat::parameter_accepts(change, pair, field.before(), field.after())
                    || Self::safe(field, pair)
            }
            Field::Type => {
                compat::same_type(change, pair, field.before(), field.after())
                    || Self::safe(field, pair)
                    || Self::component_type(field, pair, change)
            }
            Field::Returns => {
                compat::return_compatible(change, pair, field.before(), field.after())
                    || compat::return_unproven(change, field.before(), field.after())
            }
            _ => Self::safe(field, pair),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
