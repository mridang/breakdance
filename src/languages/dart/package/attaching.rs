//! Puts the annotations and the `factory` keyword that a member's own page declares onto the
//! member.

use super::{Ctor, Kind, MemberSources, Package, Sig};
use crate::base::html::Entry;

impl Package {
    /// Attaches the member sources: class members are keyed by their class, and the top-level
    /// members of the entry library `lib` by the library.
    pub(crate) fn attach(&mut self, sources: &MemberSources, lib: &str) {
        for decl in self.declarations_mut() {
            let owner = decl.name.clone();
            for m in decl.members.iter_mut() {
                let member = matches!(
                    m.sig.kind,
                    Kind::Constructor | Kind::Method | Kind::Getter | Kind::Setter | Kind::Field
                );
                if member {
                    let ctor = m.sig.kind == Kind::Constructor;
                    apply(m, sources, &owner, ctor);
                }
            }
        }
        for list in [
            &mut self.functions,
            &mut self.getters,
            &mut self.setters,
            &mut self.variables,
        ] {
            for m in list.iter_mut() {
                apply(m, sources, lib, false);
            }
        }
    }

    /// Every class-like declaration of the package, mutably.
    fn declarations_mut(&mut self) -> impl Iterator<Item = &mut Entry<Sig>> {
        self.classes
            .iter_mut()
            .chain(self.mixins.iter_mut())
            .chain(self.enums.iter_mut())
            .chain(self.extensions.iter_mut())
            .chain(self.extension_types.iter_mut())
    }
}

/// Adds the annotations a member page declares for `m`, and makes a constructor a factory when its
/// page says so.
fn apply(m: &mut Entry<Sig>, sources: &MemberSources, owner: &str, ctor: bool) {
    let Some((annotations, factory)) = sources.get(owner, &m.name) else {
        return;
    };
    for ann in annotations {
        if !m.labels.contains(ann) {
            m.labels.push(ann.clone());
        }
    }
    if ctor && *factory {
        m.sig.ctor = Some(Ctor::Factory);
    }
}
