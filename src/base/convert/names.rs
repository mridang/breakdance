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

/// The declared ids of a snapshot, and the package it analyses.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Names {
    /// The package the snapshot analyses, as a qualified prefix; empty when it is not known.
    package: String,
    /// Every id the snapshot declares.
    declared: BTreeSet<String>,
}

impl Names {
    /// The names of an analysed package, with no declared ids yet.
    pub fn new(package: &str) -> Self {
        Self {
            package: package.to_string(),
            declared: BTreeSet::new(),
        }
    }

    /// These names with more declared ids added.
    pub fn with_declared(self, ids: impl IntoIterator<Item = String>) -> Self {
        Self {
            declared: self.declared.into_iter().chain(ids).collect(),
            ..self
        }
    }

    /// The analysed package.
    pub fn package(&self) -> &str {
        &self.package
    }

    /// Whether the snapshot declares an id.
    pub fn is_declared(&self, id: &str) -> bool {
        self.declared.contains(id)
    }

    /// Whether a qualified name lies under the analysed package, joined by `separator`. A package
    /// that is not known owns no name.
    pub fn is_own(&self, name: &str, separator: &str) -> bool {
        !self.package.is_empty() && name.starts_with(&format!("{}{separator}", self.package))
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
