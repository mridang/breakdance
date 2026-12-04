//! Files the entries the readers produce into the sections of a package.

use super::{MemberSources, Package, Sig};
use crate::base::html::Entry;

impl Package {
    /// Files one entry: a member page into the sources, where the first page of a member wins; a
    /// declaration into its section, with its members; a library member into its list.
    pub(crate) fn file(&mut self, mut e: Entry<Sig>, sources: &mut MemberSources) {
        if let Some(source) = e.sig.source.take() {
            sources.keep_first(&e.name, source);
            return;
        }
        let list = match e.sig.kind {
            super::Kind::Class => &mut self.classes,
            super::Kind::Mixin => &mut self.mixins,
            super::Kind::Enum => &mut self.enums,
            super::Kind::Extension => &mut self.extensions,
            super::Kind::ExtensionType => &mut self.extension_types,
            super::Kind::Typedef => &mut self.typedefs,
            super::Kind::Function => &mut self.functions,
            super::Kind::Getter => &mut self.getters,
            super::Kind::Setter => &mut self.setters,
            super::Kind::Variable => &mut self.variables,
            _ => return,
        };
        list.push(e);
    }
}
