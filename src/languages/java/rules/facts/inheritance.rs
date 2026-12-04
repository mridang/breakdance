//! The members a Java type has as japicmp sees them: its own, then those it inherits.

use super::member::Member;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::{SymbolKind, Visibility};
use std::collections::{HashMap, HashSet};

/// The members of each container of a side, inherited ones included, keyed the way the Cozo
/// `jmem` relation keys them.
pub(crate) trait Inheritance {
    /// The members of `container`: the symbols `effective` gives, kept when the container
    /// declares them or when they are neither constructors nor private. A container the side
    /// does not declare has no members, even when symbols still name it as their parent.
    fn members(&self, container: &str) -> Vec<&Symbol>;

    /// The signatures of the members of `container`.
    fn signatures(&self, container: &str) -> HashSet<&str>;

    /// The symbols `container` has: its own, then those inherited from its supertypes whose
    /// simple name it does not declare itself. A container already on `path` (a cycle in the
    /// supertypes) contributes nothing, so the walk ends.
    fn effective(&self, container: &str, path: &HashSet<String>) -> Vec<&Symbol>;

    /// The symbols with each qualified name kept once, where it first appears.
    fn distinct(symbols: Vec<&Symbol>) -> Vec<&Symbol>;
}

impl Inheritance for Side {
    fn members(&self, container: &str) -> Vec<&Symbol> {
        let found = match self.declares(container) {
            true => self.effective(container, &HashSet::new()),
            false => Vec::new(),
        };
        found
            .into_iter()
            .filter(|symbol| {
                symbol.parent() == Some(container)
                    || (!symbol.is_kind(SymbolKind::Constructor)
                        && symbol.visibility() != Some(Visibility::Private))
            })
            .collect()
    }

    fn signatures(&self, container: &str) -> HashSet<&str> {
        self.members(container)
            .into_iter()
            .map(Member::signature)
            .collect()
    }

    fn effective(&self, container: &str, path: &HashSet<String>) -> Vec<&Symbol> {
        if path.contains(container) {
            return Vec::new();
        }
        let path: HashSet<String> = path
            .iter()
            .cloned()
            .chain([container.to_string()])
            .collect();
        let own = self.children(container);
        let declared: HashSet<&str> = own.iter().map(|symbol| symbol.name()).collect();
        let bases = self
            .get(container)
            .map(|symbol| symbol.shape().supertype_names());
        let inherited = bases
            .into_iter()
            .flatten()
            .flat_map(|base| self.effective(base, &path))
            .filter(|symbol| !declared.contains(symbol.name()));
        Side::distinct(own.iter().copied().chain(inherited).collect())
    }

    fn distinct(symbols: Vec<&Symbol>) -> Vec<&Symbol> {
        let first: HashMap<&str, usize> = symbols
            .iter()
            .enumerate()
            .rev()
            .map(|(at, symbol)| (symbol.qualified(), at))
            .collect();
        symbols
            .iter()
            .enumerate()
            .filter(|(at, symbol)| first[symbol.qualified()] == *at)
            .map(|(_, symbol)| *symbol)
            .collect()
    }
}
