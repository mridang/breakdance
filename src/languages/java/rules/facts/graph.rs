//! Derived relations of a side: public symbols, and the members each container has, inherited ones
//! included.

use super::{Member, Side, sig_of};
use crate::ir::vocab::{SymbolKind, Visibility};
use std::collections::{HashMap, HashSet};

impl Side {
    pub(super) fn public_symbols(&self) -> HashSet<String> {
        (0..self.syms.len())
            .filter(|&i| self.chain_is_public(i))
            .map(|i| self.syms[i].qualified.clone())
            .collect()
    }

    /// Public, and every container up to the top level is public too. A container that is not in
    /// the snapshot ends the chain as not public. The walk is bounded by the symbol count, so a
    /// cycle in the parents cannot loop.
    fn chain_is_public(&self, start: usize) -> bool {
        let mut current = start;
        for _ in 0..=self.syms.len() {
            let sym = &self.syms[current];
            if sym.visibility != Some(Visibility::Public) {
                return false;
            }
            match &sym.parent {
                None => return true,
                Some(parent) => match self.index.get(parent) {
                    Some(&next) => current = next,
                    None => return false,
                },
            }
        }
        false
    }

    pub(super) fn compute_members(&mut self) {
        let mut memo: HashMap<String, Vec<usize>> = HashMap::new();
        let containers: Vec<String> = self.syms.iter().map(|s| s.qualified.clone()).collect();
        let mut members = HashMap::new();
        for container in containers {
            if members.contains_key(&container) {
                continue;
            }
            let effective = self.effective(&container, &mut memo);
            let mut out = Vec::new();
            for i in effective {
                let sym = &self.syms[i];
                let own = sym.parent.as_deref() == Some(container.as_str());
                let inherited_ok = sym.kind != Some(SymbolKind::Constructor)
                    && sym.visibility != Some(Visibility::Private);
                if own || inherited_ok {
                    out.push(Member {
                        sig: sig_of(&sym.qualified).to_string(),
                        id: sym.qualified.clone(),
                    });
                }
            }
            members.insert(container, out);
        }
        for (container, list) in &members {
            for m in list {
                self.declared
                    .entry((container.clone(), m.sig.clone()))
                    .or_default()
                    .push(m.id.clone());
            }
        }
        self.members = members;
    }

    /// Symbol indices that are members of `container`: its own, then those inherited from its
    /// supertypes whose name the container does not declare itself (`eff`). A cycle in the
    /// supertypes ends the recursion instead of looping forever.
    fn effective(&self, container: &str, memo: &mut HashMap<String, Vec<usize>>) -> Vec<usize> {
        if let Some(done) = memo.get(container) {
            return done.clone();
        }
        memo.insert(container.to_string(), Vec::new());
        let own: Vec<usize> = self.children.get(container).cloned().unwrap_or_default();
        let declared: HashSet<&str> = own.iter().map(|&i| self.syms[i].name.as_str()).collect();
        let mut seen: HashSet<usize> = own.iter().copied().collect();
        let mut out = own;
        let supers = self
            .index
            .get(container)
            .map(|&i| self.syms[i].supers.clone())
            .unwrap_or_default();
        for base in supers {
            for i in self.effective(&base, memo) {
                if !declared.contains(self.syms[i].name.as_str()) && seen.insert(i) {
                    out.push(i);
                }
            }
        }
        memo.insert(container.to_string(), out.clone());
        out
    }
}
