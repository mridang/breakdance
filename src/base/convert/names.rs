//! The names a snapshot declares, and the resolution of a written name against them.
//!
//! A [`Names`] knows the ids of every symbol the snapshot declares and the package the snapshot
//! analyses. It answers three questions a converter asks about a name: is it declared here, which
//! declared id does it mean from a given namespace, and is it a name of the analysed package.
//!
//! Migration, per language, replaces:
//! - `java/convert.rs`: `Names` (the `types` set and `package`) and `common_package`'s result.
//! - `dart/types.rs`: `Names::new` and `Names::top_id`, with the id table left to the language.
//! - `php/types.rs`: `Ctx::new` (the `classes` table and `package`) and `Namespace::common`.
//! - `ruby/convert.rs`: `Ctx::resolve` (the outward namespace search) and `package_root`.
//! - `python/convert.rs`: `Ctx::resolve_name` and `Ctx::is_own`, with the module tree left to the
//!   language.
//! - `dotnet/convert.rs`: `Ctx::known` and the `assembly` prefix of `Ctx::origin`.

use std::collections::BTreeSet;
use std::iter::{once, successors};

/// Which names count as the analysed package's own, beyond those under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OwnMatch {
    /// Only names under the package, `package` followed by the separator. The default, which
    /// Java, Python and the other dotted languages use.
    #[default]
    Under,
    /// Names under the package, and the package's own name too. Go needs this, since a module path
    /// names the module itself as well as the packages inside it.
    UnderOrSelf,
}

/// The declared ids of a snapshot, and the package it analyses.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Names {
    /// The package the snapshot analyses, as a qualified prefix; empty when it is not known.
    package: String,
    /// Every id the snapshot declares.
    declared: BTreeSet<String>,
    /// Whether a written name that is no declared id may match a declared id by its bare name,
    /// the part after the last separator. The Dart reader uses this, since Dart writes a type
    /// by its bare name.
    bare: bool,
    /// Which names count as the package's own.
    own: OwnMatch,
}

impl Names {
    /// The names of an analysed package, with no declared ids yet. A name is the package's own
    /// when it lies under the package; see [`Names::with_own_match`] to count the package itself.
    pub fn new(package: &str) -> Self {
        Self {
            package: package.to_string(),
            declared: BTreeSet::new(),
            bare: false,
            own: OwnMatch::default(),
        }
    }

    /// These names with the rule for which names count as the package's own set. Go sets
    /// [`OwnMatch::UnderOrSelf`] for its module paths.
    pub fn with_own_match(self, own: OwnMatch) -> Self {
        Self { own, ..self }
    }

    /// These names with more declared ids added.
    pub fn with_declared(self, ids: impl IntoIterator<Item = String>) -> Self {
        Self {
            declared: self.declared.into_iter().chain(ids).collect(),
            ..self
        }
    }

    /// These names with a written name also matched against declared ids by their bare name. Dart
    /// writes a type by its bare name, so `Foo` finds the declared `lib.Foo`.
    pub fn with_bare_names(self) -> Self {
        Self { bare: true, ..self }
    }

    /// The analysed package.
    pub fn package(&self) -> &str {
        &self.package
    }

    /// Whether the snapshot declares an id.
    pub fn is_declared(&self, id: &str) -> bool {
        self.declared.contains(id)
    }

    /// The declared id a written name means: the name itself when it is declared, and otherwise,
    /// with bare names on, the first declared id whose part after the last `separator` is the
    /// name. `None` when nothing matches.
    pub fn declared_id(&self, name: &str, separator: &str) -> Option<String> {
        if self.is_declared(name) {
            Some(name.to_string())
        } else if self.bare {
            self.declared
                .iter()
                .find(|id| {
                    let bare = id.rsplit_once(separator).map_or(id.as_str(), |(_, b)| b);
                    bare == name
                })
                .cloned()
        } else {
            None
        }
    }

    /// Whether a qualified name is the analysed package's own: it lies under the package, joined
    /// by `separator`, and for [`OwnMatch::UnderOrSelf`] it may also be the package itself. A
    /// package that is not known owns no name.
    pub fn is_own(&self, name: &str, separator: &str) -> bool {
        if self.package.is_empty() {
            return false;
        }
        let under = name.starts_with(&format!("{}{separator}", self.package));
        match self.own {
            OwnMatch::Under => under,
            OwnMatch::UnderOrSelf => under || name == self.package,
        }
    }

    /// The declared id a written name means from inside `namespace`. The namespace is searched from
    /// its innermost part outwards, then the name is tried at the top level; the first candidate
    /// the snapshot declares wins. A name that no candidate declares resolves to nothing.
    pub fn resolve(&self, name: &str, namespace: &str, separator: &str) -> Option<String> {
        successors(Some(namespace), |ns| {
            ns.rsplit_once(separator).map(|(outer, _)| outer)
        })
        .filter(|ns| !ns.is_empty())
        .chain(once(""))
        .map(|ns| {
            if ns.is_empty() {
                name.to_string()
            } else {
                format!("{ns}{separator}{name}")
            }
        })
        .find(|candidate| self.is_declared(candidate))
    }
}

#[cfg(test)]
#[path = "names.test.rs"]
mod tests;
