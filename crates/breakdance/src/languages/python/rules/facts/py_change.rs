//! A change as Griffe's diff reads it: the containers it recurses into, the public members it
//! compares, and the canonical names of the bases of a class.

use super::lineage::Lineage;
use super::param::{ParamChange, ParamDetail};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;
use crate::ir::vocab::SymbolKind;
use std::collections::HashSet;

/// A change as Griffe's diff reads it. Its containers are the packages on both sides, and the
/// modules and classes of the same Griffe kind on both sides inside them.
pub(crate) struct PyChange<'a> {
    change: &'a Change,
    containers: HashSet<String>,
}

impl<'a> PyChange<'a> {
    /// The Griffe reading of the change, with the containers its diff recurses into.
    pub(crate) fn of(change: &'a Change) -> Self {
        Self {
            change,
            containers: Self::containers(change.base(), change.head()),
        }
    }

    /// Whether the old member sits in a class, such as a method or an attribute of a class.
    pub(crate) fn in_class(&self, pair: &MemberPair<'a>) -> bool {
        self.change
            .base()
            .parent_of(pair.old)
            .is_some_and(|owner| MemberPair::griffe(owner.kind()) == Some("class"))
    }

    /// Old public members of shared containers that the new side no longer has. A member of a
    /// class that both sides only re-export is left to the module that defines the class.
    pub(crate) fn removed(&self) -> Vec<&'a Symbol> {
        let (old, new) = (self.change.base(), self.change.head());
        self.public_members()
            .filter(|member| Self::member(new, member.qualified()).is_none())
            .filter(|member| !self.change.lost_with_parent(member))
            .filter(|member| {
                let owner = old.parent_of(member);
                let kept = owner.and_then(|owner| new.get(owner.qualified()));
                !owner
                    .zip(kept)
                    .is_some_and(|(o, n)| Self::reexported(old, o) && Self::reexported(new, n))
            })
            .collect()
    }

    /// Whether the symbol, or a class or module that holds it, is a package's re-export of an
    /// object another module defines. That module reports the object's own changes.
    pub(crate) fn reexported(side: &Side, symbol: &Symbol) -> bool {
        let mut at = Some(symbol);
        while let Some(current) = at {
            if current.shape().attribute("ext.reexport") == Some("true") {
                return true;
            }
            at = side.parent_of(current);
        }
        false
    }

    /// Whether both sides of a pair only re-export their object, so the module that defines it is
    /// the one that reports its changes.
    pub(crate) fn mirrored(&self, pair: &MemberPair<'a>) -> bool {
        Self::reexported(self.change.base(), pair.old)
            && Self::reexported(self.change.head(), pair.new)
    }

    /// Old public members of shared containers that have a new counterpart, both with a Griffe
    /// kind.
    pub(crate) fn pairs(&self) -> Vec<MemberPair<'a>> {
        let new = self.change.head();
        self.public_members()
            .filter_map(|old| MemberPair::of(old, Self::member(new, old.qualified())?))
            .filter(|pair| !self.mirrored(pair))
            .collect()
    }

    /// The hits each pair `keep` accepts gives, built by `grade` from the pair.
    pub(crate) fn hits(
        &self,
        keep: fn(&MemberPair<'a>) -> bool,
        grade: impl Fn(&MemberPair<'a>) -> Vec<Hit>,
    ) -> Vec<Hit> {
        self.pairs()
            .into_iter()
            .filter(keep)
            .flat_map(|pair| grade(&pair))
            .collect()
    }

    /// One hit at the new function for each parameter `detail` reports on a function pair, with
    /// the parameter and the change `code` names.
    pub(crate) fn param_hits(
        &self,
        code: Code,
        detail: fn(&ParamChange<'a>) -> Vec<ParamDetail>,
    ) -> Vec<Hit> {
        self.hits(MemberPair::is_function, |pair| {
            let params = ParamChange::new(pair.old.params(), pair.new.params())
                .with_lineage(Lineage::of(self.change, pair.old, pair.new));
            detail(&params)
                .into_iter()
                .map(|found| found.hit(pair.new, code))
                .collect()
        })
    }

    /// Whether a function of the old side is, on the new side, an attribute that names another
    /// function of the new side, `old_name = new_name`, and that function takes every call the old
    /// one took, so the old name still works.
    pub(crate) fn kept_as_alias(change: &Change, old: &Symbol, new: &Symbol) -> bool {
        let callable = |symbol: &Symbol| {
            MemberPair::griffe(symbol.kind()) == Some("function")
                && !symbol.is_kind(SymbolKind::Property)
        };
        let target = || {
            let value = new
                .value_text()
                .map(str::trim)
                .filter(|value| value.split('.').all(Self::is_identifier))?;
            let side = change.head();
            let sibling = new.parent().map(|parent| format!("{parent}.{value}"));
            sibling
                .and_then(|path| side.get(&path))
                .or_else(|| side.get(value))
                .filter(|target| callable(target))
        };
        let takes_calls = |target: &Symbol| {
            let params = ParamChange::new(old.params(), target.params())
                .with_lineage(Lineage::of(change, old, target));
            [
                params.removed(),
                params.added_required(),
                params.kind_changed(),
                params.type_changed(),
            ]
            .iter()
            .all(Vec::is_empty)
        };
        callable(old)
            && MemberPair::griffe(new.kind()) == Some("attribute")
            && target().is_some_and(takes_calls)
    }

    /// Whether the text is one Python identifier.
    fn is_identifier(text: &str) -> bool {
        let mut chars = text.chars();
        chars
            .next()
            .is_some_and(|first| first.is_alphabetic() || first == '_')
            && chars.all(|c| c.is_alphanumeric() || c == '_')
    }

    /// The canonical bases of the old class of a pair that the new class no longer lists.
    pub(crate) fn removed_bases(&self, pair: &MemberPair<'a>) -> Vec<String> {
        let after = Self::bases(self.change.head(), pair.new);
        let lineage = Lineage::of(self.change, pair.old, pair.new);
        let written = pair.old.shape().related("extends");
        Self::bases(self.change.base(), pair.old)
            .into_iter()
            .zip(written)
            .filter(|(base, _)| !after.contains(base))
            .filter(|(_, text)| !lineage.kept(text))
            .map(|(base, _)| base)
            .collect()
    }

    /// The canonical names of the `extends` bases of a class, in declaration order.
    fn bases(side: &Side, class: &Symbol) -> Vec<String> {
        class
            .shape()
            .related("extends")
            .into_iter()
            .map(|text| Self::canonical_base(side, class, text))
            .collect()
    }

    /// The canonical name of a base written as `text` in `class`. An import alias in the class's
    /// scope wins and names its resolved target. Otherwise a sibling symbol of that name in the
    /// same scope names itself. Otherwise the text stands.
    fn canonical_base(side: &Side, class: &Symbol, text: &str) -> String {
        let qualified = side
            .parent_of(class)
            .map(|scope| format!("{}.{text}", scope.qualified()));
        let symbol = qualified.as_deref().and_then(|name| side.get(name));
        let alias = symbol.and_then(|s| s.shape().attribute("ext.alias_of"));
        match (alias, symbol, qualified) {
            (Some(raw), _, _) => serde_json::from_str(raw).unwrap_or_else(|_| raw.to_string()),
            (None, Some(s), Some(name)) if s.kind().is_some() => name,
            _ => text.to_string(),
        }
    }

    /// Public members of the shared containers, on the old side, in snapshot order.
    fn public_members(&self) -> impl Iterator<Item = &'a Symbol> {
        let old = self.change.base();
        old.symbols().iter().filter(move |member| {
            old.is_public_chain(member) && Self::inside(old, member, &self.containers)
        })
    }

    /// Whether the side declares the enclosing symbol of `symbol` and it is one of `containers`.
    fn inside(side: &Side, symbol: &Symbol, containers: &HashSet<String>) -> bool {
        side.parent_of(symbol)
            .is_some_and(|parent| containers.contains(parent.qualified()))
    }

    /// A member: the symbol with this qualified name, when the side declares its container.
    fn member<'s>(side: &'s Side, qualified: &str) -> Option<&'s Symbol> {
        side.get(qualified)
            .filter(|symbol| side.parent_of(symbol).is_some())
    }

    /// The containers the diff recurses into, grown from every package both sides share.
    fn containers(old: &Side, new: &Side) -> HashSet<String> {
        let packages = old
            .symbols()
            .iter()
            .filter(|s| s.is_kind(SymbolKind::Package))
            .filter(|s| {
                new.get(s.qualified())
                    .is_some_and(|n| n.is_kind(SymbolKind::Package))
            })
            .map(|s| s.qualified().to_string())
            .collect();
        Self::grow(old, new, packages)
    }

    /// One round of growing the containers: every module or class of the same Griffe kind on
    /// both sides whose container is already known. Rounds repeat until nothing is added.
    fn grow(old: &Side, new: &Side, known: HashSet<String>) -> HashSet<String> {
        let grown: HashSet<String> = old
            .symbols()
            .iter()
            .filter(|s| {
                Self::inside(old, s, &known)
                    && !known.contains(s.qualified())
                    && Self::recurses_into(new, s)
            })
            .map(|s| s.qualified().to_string())
            .chain(known.iter().cloned())
            .collect();
        if grown.len() == known.len() {
            known
        } else {
            Self::grow(old, new, grown)
        }
    }

    /// Whether the diff recurses into an old symbol: its new counterpart is a module or class of
    /// the same Griffe kind.
    fn recurses_into(new: &Side, symbol: &Symbol) -> bool {
        let pair = Self::member(new, symbol.qualified()).and_then(|n| MemberPair::of(symbol, n));
        pair.is_some_and(|pair| !pair.kind_changed() && matches!(pair.kinds.0, "module" | "class"))
    }
}

/// An old member and the new member at the same path, with the Griffe kind of each. Both have
/// one, so the diff can compare them.
pub(crate) struct MemberPair<'a> {
    /// The old-side symbol.
    pub(crate) old: &'a Symbol,
    /// The new-side symbol.
    pub(crate) new: &'a Symbol,
    kinds: (&'static str, &'static str),
}

impl<'a> MemberPair<'a> {
    /// Pairs two symbols, or `None` when either has no Griffe kind.
    fn of(old: &'a Symbol, new: &'a Symbol) -> Option<Self> {
        let kinds = (Self::griffe(old.kind())?, Self::griffe(new.kind())?);
        Some(MemberPair { old, new, kinds })
    }

    /// The word for the Griffe kind a symbol kind is compared as: `module`, `class`, `function`,
    /// `attribute` or `type_alias`. `None` for a kind Griffe's diff does not compare, so such a
    /// symbol never forms a pair.
    pub(crate) fn griffe(kind: Option<SymbolKind>) -> Option<&'static str> {
        use SymbolKind as K;
        Some(match kind? {
            K::Package => "module",
            K::Class
            | K::Protocol
            | K::Enum
            | K::Mixin
            | K::Struct
            | K::Interface
            | K::Trait
            | K::Union => "class",
            K::Function | K::Method | K::Constructor | K::Property => "function",
            K::Variable | K::Field | K::Constant => "attribute",
            K::TypeAlias => "type_alias",
            _ => return None,
        })
    }

    /// Whether the member changed its Griffe kind, such as a function that became an attribute.
    pub(crate) fn kind_changed(&self) -> bool {
        self.kinds.0 != self.kinds.1
    }

    /// The Griffe kinds of the old and the new member, in Griffe's words.
    pub(crate) fn kinds(&self) -> (&'static str, &'static str) {
        self.kinds
    }

    /// Whether both sides are functions.
    pub(crate) fn is_function(&self) -> bool {
        self.kinds == ("function", "function")
    }

    /// Whether both sides are attributes, such as a class attribute or a module variable.
    pub(crate) fn is_attribute(&self) -> bool {
        self.kinds == ("attribute", "attribute")
    }

    /// Whether both sides are classes.
    pub(crate) fn is_class(&self) -> bool {
        self.kinds == ("class", "class")
    }
}
