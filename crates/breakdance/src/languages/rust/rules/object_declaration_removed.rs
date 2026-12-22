//! Breakage rule `OBJECT_DECLARATION_REMOVED` for Rust.

use super::facts::Extension;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;
use crate::ir::vocab::Visibility;
use std::collections::BTreeSet;

/// A public item of the old snapshot has no item of the same path in the new snapshot, and no
/// re-export gives it that path again.
///
/// Example: `pub fn old_name() {}` is deleted. A rename that keeps the old name as
/// `pub use self::new_name as old_name;` is not a removal: the module page lists the name under
/// Re-exports, and `old_name()` still compiles.
///
/// Why it breaks: any use of the removed path stops compiling.
///
/// Exceptions: an item the new snapshot re-exports under its old path as an item of the same
/// kind, and a member of a removed item, which the finding of the item covers. A member of an item
/// that is now a re-export of another is reported when the item it now names has no such member.
pub struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let aliases = Self::aliases(change);
        change
            .base()
            .symbols()
            .iter()
            .filter(|symbol| symbol.visibility() == Some(Visibility::Public))
            .filter(|symbol| !change.head().declares(symbol.qualified()))
            .filter(|symbol| Self::removed(change, &aliases, symbol))
            .map(Hit::at)
            .collect()
    }
}

/// Where a re-export in the new snapshot carries an item of the old one.
enum Carried {
    /// The item itself, re-exported as an item of the same kind.
    Item,
    /// A member of an item that is now a re-export, at its path under the item it names.
    Member(String),
}

impl ObjectDeclarationRemoved {
    /// Each path the new snapshot re-exports an item of the crate under, with the item.
    pub(crate) fn aliases(change: &Change) -> Vec<(String, &Symbol)> {
        Self::reexports(change.head())
    }

    /// Each path the snapshot re-exports an item of the crate under, with the item.
    fn reexports(side: &Side) -> Vec<(String, &Symbol)> {
        side.symbols()
            .iter()
            .flat_map(|symbol| {
                Extension::list(symbol, "reexported_as")
                    .into_iter()
                    .map(move |name| (name, symbol))
            })
            .collect()
    }

    /// Whether the new snapshot declares the path as an item of its own that is the old item
    /// itself, as when `#[doc(inline)]` makes the page of the module show the item the re-export
    /// pointed at. The path still resolves to the same item, so nothing was removed there.
    pub(crate) fn inlined(change: &Change, original: &Symbol, path: &str) -> bool {
        change.head().get(path).is_some_and(|shown| {
            Self::same_declaration((change.base(), original), (change.head(), shown))
        })
    }

    /// Whether a glob re-export of the new snapshot gives the path to the item: the module that
    /// holds the path re-exports a module that declares a public item of the same kind under the
    /// last name of the path, as `pub use self::gl::*;` does for `gl::Item`.
    pub(crate) fn globbed(change: &Change, original: &Symbol, path: &str) -> bool {
        let Some((module, name)) = path.rsplit_once("::") else {
            return false;
        };
        change.head().get(module).is_some_and(|holder| {
            Extension::list(holder, "glob_reexports")
                .iter()
                .filter_map(|source| change.head().get(&format!("{source}::{name}")))
                .any(|shown| {
                    shown.visibility() == Some(Visibility::Public)
                        && shown.source_kind() == original.source_kind()
                })
        })
    }

    /// Whether the new item is the one the path was a re-export of in the old snapshot.
    fn was_reexported(change: &Change, symbol: &Symbol) -> bool {
        Self::reexports(change.base())
            .iter()
            .any(|(path, original)| {
                path == symbol.qualified()
                    && Self::same_declaration((change.base(), original), (change.head(), symbol))
            })
    }

    /// Whether two items are the same declaration: the same kind, type parameters and members.
    fn same_declaration(old: (&Side, &Symbol), new: (&Side, &Symbol)) -> bool {
        let members = |(side, symbol): (&Side, &Symbol)| -> BTreeSet<String> {
            side.children(symbol.qualified())
                .iter()
                .map(|member| member.name().to_string())
                .collect()
        };
        let parameters = |symbol: &Symbol| -> Vec<String> {
            symbol
                .shape()
                .type_params()
                .iter()
                .map(|p| p.name().to_string())
                .collect()
        };
        old.1.source_kind() == new.1.source_kind()
            && parameters(old.1) == parameters(new.1)
            && members(old) == members(new)
    }

    /// How a re-export carries the symbol, when one does.
    fn carried(aliases: &[(String, &Symbol)], symbol: &Symbol) -> Option<Carried> {
        let path = symbol.qualified();
        aliases.iter().find_map(|(name, item)| {
            if name == path {
                return (item.source_kind() == symbol.source_kind()).then_some(Carried::Item);
            }
            let rest = path.strip_prefix(name.as_str())?;
            let member = rest.starts_with("::") || rest.starts_with('.');
            member.then(|| Carried::Member(format!("{}{rest}", item.qualified())))
        })
    }

    /// Whether a re-export in the new snapshot keeps the symbol reachable under its old path: it
    /// re-exports the item itself, or the item it now names has the member.
    pub(crate) fn kept(change: &Change, aliases: &[(String, &Symbol)], symbol: &Symbol) -> bool {
        match Self::carried(aliases, symbol) {
            Some(Carried::Item) => true,
            Some(Carried::Member(now)) => change.head().declares(&now),
            None => false,
        }
    }

    /// The public items of the listed kinds that the new snapshot adds, except those that only moved:
    /// an item of the same kind whose old path the new snapshot no longer declares but re-exports
    /// from the new place, such as a struct moved into a submodule and `pub use`d at its old path.
    pub(crate) fn added<'a>(change: &'a Change, kinds: &[&str]) -> Vec<&'a Symbol> {
        let aliases = Self::aliases(change);
        change
            .added(kinds)
            .into_iter()
            .filter(|symbol| !Self::moved(change, &aliases, symbol))
            .filter(|symbol| !Self::was_reexported(change, symbol))
            .collect()
    }

    /// Whether an old public item of the same kind lost its path to the new symbol: the new
    /// snapshot does not declare the old path, and a re-export of the new symbol, or of the module
    /// that holds it, gives it back.
    fn moved(change: &Change, aliases: &[(String, &Symbol)], symbol: &Symbol) -> bool {
        aliases.iter().any(|(name, item)| {
            symbol
                .qualified()
                .strip_prefix(item.qualified())
                .filter(|rest| rest.is_empty() || rest.starts_with("::"))
                .map(|rest| format!("{name}{rest}"))
                .is_some_and(|old| {
                    !change.head().declares(&old)
                        && change.base().get(&old).is_some_and(|was| {
                            was.visibility() == Some(Visibility::Public)
                                && was.source_kind() == symbol.source_kind()
                        })
                })
        })
    }

    /// Whether the symbol, which the new snapshot does not declare, counts as removed.
    fn removed(change: &Change, aliases: &[(String, &Symbol)], symbol: &Symbol) -> bool {
        match Self::carried(aliases, symbol) {
            Some(Carried::Item) => false,
            Some(Carried::Member(now)) => {
                !change.head().declares(&now)
                    && owner_of(&now).is_some_and(|owner| change.head().declares(owner))
            }
            None => symbol
                .parent()
                .is_none_or(|owner| change.head().declares(owner)),
        }
    }
}

/// The path of the item that holds the member at `path`: a field is written `Type.field`, and an
/// associated item `Type::item`.
fn owner_of(path: &str) -> Option<&str> {
    let at = [path.rfind('.'), path.rfind("::")]
        .into_iter()
        .flatten()
        .max()?;
    Some(&path[..at])
}
