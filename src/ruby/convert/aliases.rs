//! Resolves the aliases: each alias copies its target's symbol, or is noted as unresolved when the
//! target is missing.

use super::ext::Ext;
use super::merge::Merge;
use crate::model::{Kind, Symbol, Unresolved, Visibility};

/// Adds every pending alias as a symbol that copies its target, keeping the method when one is
/// already defined.
pub(crate) fn aliases(m: &mut Merge<'_>) {
    for (owner, new, old) in std::mem::take(&mut m.aliases) {
        let id = format!("{owner}#{new}");
        let old_id = format!("{owner}#{old}");
        let defined = m.macc.get(&id).is_some_and(|x| x.yard.is_some());
        if m.syms.contains_key(&id) && defined {
            if let Some(s) = m.syms.get_mut(&id) {
                Ext::new(&mut s.ext).set_text("alias_of", &old);
            }
            continue;
        }
        let mut s = match m.syms.get(&old_id) {
            Some(o) => {
                let mut c = o.clone();
                c.id = id.clone();
                c.name = new.clone();
                c
            }
            None => {
                m.un.push(Unresolved {
                    symbol: Some(id.clone()),
                    reason: format!("alias target {old} not found"),
                });
                let mut c = Symbol::new(&id, Kind::Method, &new);
                c.parent = Some(owner.clone());
                c.visibility = Visibility::Public;
                c
            }
        };
        Ext::new(&mut s.ext).set_text("alias_of", &old);
        m.syms.insert(id, s);
    }
}
