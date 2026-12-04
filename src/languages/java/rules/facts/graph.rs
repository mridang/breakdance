//! Derived relations of a side: public symbols, and the members each container has, inherited ones
//! included.

use super::distinct::Distinct;
use super::{Member, Side};
use crate::ir::vocab::SymbolKind;
use std::collections::{HashMap, HashSet};
use std::iter::once;

impl Side {
    /// The qualified names of the symbols that are public with every container public too.
    pub(super) fn public_symbols(&self) -> HashSet<String> {
        (0..self.syms.len())
            .filter(|&i| self.chain_is_public(i, self.syms.len()))
            .map(|i| self.syms[i].qualified.clone())
            .collect()
    }

    /// Public, and every container up to the top level is public too. A container that is not in
    /// the snapshot ends the chain as not public. The walk takes at most `steps` hops, so a cycle
    /// in the parents cannot loop.
    fn chain_is_public(&self, start: usize, steps: usize) -> bool {
        let sym = &self.syms[start];
        match &sym.parent {
            _ if !sym.is_public() => false,
            None => true,
            Some(parent) => match self.index.get(parent) {
                Some(&next) if steps > 0 => self.chain_is_public(next, steps - 1),
                _ => false,
            },
        }
    }

    /// Every container's members, declared or inherited, keyed by the container's qualified name.
    pub(super) fn compute_members(&self) -> HashMap<String, Vec<Member>> {
        self.syms
            .iter()
            .map(|sym| sym.qualified.as_str())
            .map(|container| (container.to_string(), self.members_of(container)))
            .collect()
    }

    /// The members of one container, as `jmem` gives them: the symbols of `effective`, kept when
    /// the container declares them or they are not constructors and not private.
    fn members_of(&self, container: &str) -> Vec<Member> {
        self.effective(container, &HashSet::new())
            .into_iter()
            .map(|i| &self.syms[i])
            .filter(|sym| {
                sym.is_declared_by(container)
                    || (!sym.is_kind(SymbolKind::Constructor) && !sym.is_private())
            })
            .map(|sym| Member {
                sig: sym.signature().to_string(),
                id: sym.qualified.clone(),
            })
            .collect()
    }

    /// Symbol indices that are members of `container`: its own, then those inherited from its
    /// supertypes whose name the container does not declare itself. A container already on the
    /// `path` (a cycle in the supertypes) contributes nothing, so the recursion ends.
    fn effective(&self, container: &str, path: &HashSet<String>) -> Vec<usize> {
        if path.contains(container) {
            return Vec::new();
        }
        let path: HashSet<String> = path
            .iter()
            .cloned()
            .chain(once(container.to_string()))
            .collect();
        let own: Vec<usize> = self.children.get(container).cloned().unwrap_or_default();
        let declared: HashSet<&str> = own.iter().map(|&i| self.syms[i].name.as_str()).collect();
        let supers = self
            .index
            .get(container)
            .map(|&i| self.syms[i].supers.clone())
            .unwrap_or_default();
        let inherited = supers
            .iter()
            .flat_map(|base| self.effective(base, &path))
            .filter(|&i| !declared.contains(self.syms[i].name.as_str()));
        Distinct::of(own.into_iter().chain(inherited).collect()).into_vec()
    }
}
