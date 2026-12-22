//! The Dart reading of the complete comparison: a removed override of an `Object` member is not a
//! removal, and a field change that the named Dart rules grade as safe is safe here too.

use super::facts::dart_change::DartChange;
use super::facts::param::Passing;
use super::facts::type_change::{TypeChange, TypeText};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::{Coverage, Generic};
use crate::ir::vocab::SymbolKind;

/// The Dart coverage of the complete comparison. It pairs symbols by qualified name, as the named
/// Dart rules do, and grades each type change with the same [`TypeChange`] they use.
pub(crate) struct Dart;

impl Dart {
    /// The instance members every Dart class has through `Object`.
    const OBJECT_MEMBERS: [&'static str; 5] =
        ["toString", "hashCode", "runtimeType", "noSuchMethod", "=="];

    /// Whether the class of a removed member still has it through `Object`, as every Dart class
    /// does, so dropping an override of one of those members is not a removal.
    fn still_inherited(symbol: &Symbol) -> bool {
        symbol.parent().is_some() && Self::OBJECT_MEMBERS.contains(&symbol.name())
    }

    /// Whether the change of kind is already told by the modifier row of the same change: a
    /// constant that is now a variable has lost `const`, a class that is now an interface class
    /// has gained `interface`, and a getter that is now a function or a method has lost `get`, so
    /// one row says it.
    fn kind_is_reported_by_modifier(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match (
            field.before().to_lowercase().as_str(),
            field.after().to_lowercase().as_str(),
        ) {
            ("constant", "variable") => !pair.new.has_modifier("const"),
            ("class", "interface") => pair.new.has_modifier("interface"),
            ("interface", "class") => pair.old.has_modifier("interface"),
            ("property", "function" | "method") => pair.old.has_modifier("get"),
            _ => false,
        }
    }

    /// Whether gaining the modifier leaves every caller working: `late` on a field, `const` on a
    /// constructor, and `mixin` on a class, which is then also a mixin.
    fn harmless_modifier(word: &str, pair: SymbolPair<'_>) -> bool {
        match word {
            "late" => pair.new.is_kind(SymbolKind::Field),
            "const" => pair.new.is_kind(SymbolKind::Constructor),
            "mixin" => pair.new.is_kind(SymbolKind::Class),
            _ => false,
        }
    }

    /// The parameter of the new symbol that the old parameter is, matched by name or, for two
    /// positional parameters, by position, as the named parameter rules match them.
    fn counterpart<'a>(pair: SymbolPair<'a>, old: &Param) -> Option<&'a Param> {
        pair.new.params().iter().find(|new| {
            new.name() == old.name()
                || (new.position() == old.position() && old.is_positional() && new.is_positional())
        })
    }

    /// Whether readers of the old written type still accept the new one, as the named return and
    /// read-only rules grade it. An empty type on either side is never safe.
    fn reads_kept(old: &str, new: &str, change: &Change) -> bool {
        if old.is_empty() || new.is_empty() {
            return false;
        }
        let dart = DartChange::of(change);
        let grade = TypeChange::new(old, new, dart.hierarchy());
        old == new || (!grade.is_undecided() && !grade.breaks_readers())
    }

    /// Whether writers of the old written type still fit the new one, as the named field rule
    /// grades a writable field.
    fn writes_kept(old: &str, new: &str, change: &Change) -> bool {
        let dart = DartChange::of(change);
        let grade = TypeChange::new(old, new, dart.hierarchy());
        old == new || (!grade.is_undecided() && !grade.breaks_field())
    }

    /// Whether callers still pass an argument of the old type to the new parameter type, as the
    /// named parameter rule grades it.
    fn argument_kept(old: &str, new: &str, change: &Change) -> bool {
        if old.is_empty() || new.is_empty() {
            return false;
        }
        let dart = DartChange::of(change);
        let grade = TypeChange::new(old, new, dart.hierarchy());
        old == new || (!grade.is_undecided() && !grade.breaks_argument())
    }
}

impl Dart {
    /// The type parameters of the symbol and of its owner that were renamed by position: callers
    /// write the type arguments, never the names, so a rename alone changes nothing they write.
    fn renames(pair: SymbolPair<'_>, change: &Change) -> Vec<(String, String)> {
        let owners = [
            Some(pair.old).zip(Some(pair.new)),
            change
                .base()
                .parent_of(pair.old)
                .zip(change.head().parent_of(pair.new)),
        ];
        owners
            .into_iter()
            .flatten()
            .flat_map(|(old, new)| {
                let (old, new) = (old.shape().type_params(), new.shape().type_params());
                let same = old.len() == new.len();
                let pairs = old.iter().zip(new).filter(move |_| same);
                pairs
                    .filter(|(was, now)| was.name() != now.name())
                    .map(|(was, now)| (was.name().to_string(), now.name().to_string()))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Whether the two written types are the same type once the renamed type parameters are
    /// followed, a typedef is read as the type it aliases and the parameter names of function
    /// types are left out.
    fn same_type(old: &str, new: &str, pair: SymbolPair<'_>, change: &Change) -> bool {
        let renamed = TypeText::renamed(old, &Self::renames(pair, change));
        !old.is_empty() && DartChange::spelled_alike(change, &renamed, new)
    }

    /// Whether the field is the representation of an extension type whose constructor parameter
    /// changed type: the constructor's own finding says it.
    fn representation_told_by_constructor(pair: SymbolPair<'_>, change: &Change) -> bool {
        let Some(owner) = change.head().parent_of(pair.new) else {
            return false;
        };
        if !DartChange::is_extension_type(owner) {
            return false;
        }
        let name = format!("{}.new", owner.qualified());
        let (Some(old), Some(new)) = (change.base().get(&name), change.head().get(&name)) else {
            return false;
        };
        match (old.params().first(), new.params().first()) {
            (Some(was), Some(now)) => {
                !Self::argument_kept(was.written_type(), now.written_type(), change)
            }
            _ => false,
        }
    }

    /// Whether a method or function became a getter: the kind row says it once.
    fn became_getter(pair: SymbolPair<'_>) -> bool {
        (pair.old.is_kind(SymbolKind::Method) || pair.old.is_kind(SymbolKind::Function))
            && pair.new.is_kind(SymbolKind::Property)
    }

    /// Whether the type parameters keep their order and defaults, and each bound is the
    /// old one or a looser one: dropped, or a supertype of the old bound, so every type argument
    /// that was accepted still is. A rename of a type parameter alone is no change. A bound the
    /// snapshot cannot place, such as a type parameter or an external type, is not judged
    /// loosened.
    fn bounds_loosened(pair: SymbolPair<'_>, change: &Change) -> bool {
        let (old, new) = (
            pair.old.shape().type_params(),
            pair.new.shape().type_params(),
        );
        let renames = Self::renames(pair, change);
        let rename = |text: &String| TypeText::renamed(text, &renames);
        let dart = DartChange::of(change);
        let loosened = |was: &[String], now: &[String]| match (was, now) {
            (_, []) => true,
            ([was], [now]) => {
                let grade = TypeChange::new(was, now, dart.hierarchy());
                was == now || (!grade.is_undecided() && grade.accepted_as_argument())
            }
            _ => was == now,
        };
        old.len() == new.len()
            && old.iter().zip(new).all(|(was, now)| {
                let bounds: Vec<String> = was.bounds().iter().map(rename).collect();
                was.default().map(|d| TypeText::renamed(d, &renames))
                    == now.default().map(String::from)
                    && loosened(&bounds, now.bounds())
            })
    }

    /// Whether a getter became a field that keeps its type: readers of the property read the
    /// field as before, and the field gives writers a setter they did not have. A getter that
    /// had a setter of its own is not judged here: the setter is a symbol of its own, and losing
    /// it is reported on its own.
    fn became_field(pair: SymbolPair<'_>, change: &Change) -> bool {
        let read = pair.old.returns().unwrap_or(pair.old.written_type());
        let kept = DartChange::attribute_type(pair.new)
            .is_some_and(|written| Self::reads_kept(read, written, change));
        pair.old.is_kind(SymbolKind::Property)
            && pair.old.has_modifier("get")
            && !pair.old.has_modifier("set")
            && pair.new.is_kind(SymbolKind::Field)
            && kept
    }

    /// Whether the extension or mixin that was on a type is now on a type that old one is a
    /// subtype of, as the named supertype rule judges it: everything the old type could be used
    /// with is still accepted.
    fn on_widened(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        let Some(old) = field.before().strip_prefix("on ") else {
            return false;
        };
        let dart = DartChange::of(change);
        DartChange::on_kept(pair, old, dart.hierarchy())
    }

    /// Whether the symbol is a field, a property or a getter, the attribute shapes whose written
    /// type the named rules grade.
    fn is_attribute(pair: SymbolPair<'_>) -> bool {
        pair.old.is_kind(SymbolKind::Property) || DartChange::attribute_type(pair.old).is_some()
    }

    /// Whether a plain field became a getter and a setter pair that keeps its type: the property
    /// is the getter, the setter is the symbol written with `=`, and every reader and writer of the
    /// field still compiles against the two.
    fn became_accessors(pair: SymbolPair<'_>, change: &Change) -> bool {
        let Some(old) = DartChange::attribute_type(pair.old) else {
            return false;
        };
        let setter_name = format!("{}=", pair.new.qualified());
        let Some(setter) = change.head().get(&setter_name) else {
            return false;
        };
        let read = pair.new.returns().unwrap_or(pair.new.written_type());
        let write = setter
            .params()
            .first()
            .map_or(setter.written_type(), |param| param.written_type());
        pair.new.is_kind(SymbolKind::Property)
            && Self::reads_kept(old, read, change)
            && Self::argument_kept(old, write, change)
            && Self::writes_kept(old, write, change)
    }
}

impl Coverage for Dart {
    /// A removed member the class still has is not a removal.
    fn removed(change: &Change) -> Vec<&Symbol> {
        change
            .unpublished_by_name()
            .into_iter()
            .filter(|symbol| !Self::still_inherited(symbol))
            .filter(|symbol| !DartChange::provided_by_supertype(change, symbol))
            .collect()
    }

    /// The field changes that the named Dart rules allow, judged the same way. A parameter is
    /// matched with its counterpart, so a named parameter that only moved position is not a
    /// change of its type.
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        let same_written_type = matches!(
            field.field(),
            Field::Type | Field::Returns | Field::ParamType(_)
        ) && Self::same_type(field.before(), field.after(), pair, change);
        if same_written_type {
            return true;
        }
        match field.field() {
            Field::ModifierAdded if field.after() == "get" && Self::became_getter(pair) => true,
            Field::Type if field.before().is_empty() && Self::became_getter(pair) => true,
            Field::Type if Self::representation_told_by_constructor(pair, change) => true,
            Field::Kind if Self::kind_is_reported_by_modifier(field, pair) => true,
            Field::Kind => Self::became_accessors(pair, change) || Self::became_field(pair, change),
            Field::ModifierRemoved if field.before() == "get" => Self::became_field(pair, change),
            Field::Returns if !field.before().is_empty() && field.after().is_empty() => {
                Self::became_field(pair, change)
            }
            Field::TypeParams => Self::bounds_loosened(pair, change),
            Field::SupertypeRemoved => Self::on_widened(field, pair, change),
            Field::ModifierAdded if field.after() == "final" && pair.old.has_modifier("const") => {
                true
            }
            Field::ModifierAdded if field.after() == "final" => Self::became_field(pair, change),
            Field::Value
                if pair.old.has_modifier("const")
                    && !pair.new.has_modifier("const")
                    && field.after().is_empty() =>
            {
                true
            }
            Field::Type
                if field.after().is_empty()
                    && pair.old.is_kind(SymbolKind::Property)
                    && (pair.new.is_kind(SymbolKind::Function)
                        || pair.new.is_kind(SymbolKind::Method)) =>
            {
                true
            }
            Field::ModifierAdded if matches!(field.after(), "get" | "set") => {
                Self::became_accessors(pair, change)
            }
            Field::ModifierAdded if Self::harmless_modifier(field.after(), pair) => true,
            Field::ModifierRemoved
                if matches!(field.before(), "factory" | "interface" | "base") =>
            {
                true
            }
            Field::Returns if field.before().is_empty() => Self::became_accessors(pair, change),
            Field::Returns => Self::reads_kept(field.before(), field.after(), change),
            Field::Type if Self::became_field(pair, change) => true,
            Field::Type if Self::is_attribute(pair) => {
                let (old, new) = (field.before(), field.after());
                if pair.new.name().ends_with('=') {
                    Self::argument_kept(old, new, change)
                } else {
                    Self::reads_kept(old, new, change)
                        && (DartChange::is_read_only(pair.new)
                            || Self::writes_kept(old, new, change))
                }
            }
            Field::ParamType(at) => pair
                .old
                .parameter_at(*at)
                .and_then(|old| {
                    Self::counterpart(pair, old).map(|new| {
                        Self::argument_kept(old.written_type(), new.written_type(), change)
                    })
                })
                .unwrap_or(false),
            Field::ParamPassing(at) => pair.old.parameter_at(*at).is_some_and(|old| {
                Self::counterpart(pair, old).is_some_and(|new| {
                    old.kind() == new.kind() && (!old.is_optional() || new.is_optional())
                })
            }),
            _ => Generic::safe(field, pair),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
