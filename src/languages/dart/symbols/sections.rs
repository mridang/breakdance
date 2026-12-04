//! The class-like declarations and typedefs of the entry library, and the stubs of its private
//! names, each followed by its members.

use super::builder::Builder;
use super::ext::Ext;
use super::facts::Facts;
use super::supertypes::modifiers;
use crate::base::html::Entry;
use crate::languages::dart::package::{Package, Sig, Stub};
use crate::model::{Kind, Visibility};

impl Builder {
    /// Adds the declarations of each section, in the order the sections are read.
    pub(super) fn sections(&mut self, pkg: &Package) {
        for e in &pkg.classes {
            let interface = e.labels.iter().any(|l| l == "interface");
            let kind = if interface {
                Kind::Interface
            } else {
                Kind::Class
            };
            self.declaration(e, kind, false);
        }
        for e in &pkg.mixins {
            self.declaration(e, Kind::Mixin, false);
        }
        for e in &pkg.enums {
            self.declaration(e, Kind::Enum, true);
        }
        for e in &pkg.extensions {
            self.declaration(e, Kind::Extension, false);
        }
        for e in &pkg.extension_types {
            self.declaration(e, Kind::Other, false);
        }
        for e in &pkg.typedefs {
            self.typedef(e);
        }
        for s in &pkg.hidden {
            self.stub(s);
        }
    }

    /// Adds a declaration, then its members. An extension type says so in its Dart kind.
    fn declaration(&mut self, e: &Entry<Sig>, kind: Kind, is_enum: bool) {
        let id = self.ctx.top_id(&e.name);
        let mut sym = self.base(id.clone(), kind, &e.name, Facts::declaration(e), None);
        sym.type_params = self.type_params(&e.sig.type_params);
        sym.supertypes = self.supertypes(&e.sig.supers);
        sym.modifiers = modifiers(&e.labels);
        let mut ext = Ext::new(&mut sym);
        if e.sig.kind == crate::languages::dart::package::Kind::ExtensionType {
            ext.extension_type();
        }
        if let Some(dl) = &e.sig.declared_in {
            ext.declared_in(dl);
        }
        self.out.push(sym);
        self.members(e, &id, is_enum);
    }

    /// Adds a typedef, with the type it aliases.
    fn typedef(&mut self, e: &Entry<Sig>) {
        let id = self.ctx.top_id(&e.name);
        let mut sym = self.base(id, Kind::TypeAlias, &e.name, Facts::member(e), None);
        sym.ty = e.sig.aliased.as_ref().map(|t| self.ctx.type_ref(t, None));
        self.out.push(sym);
    }

    /// Adds a stub of a private name: it is not public API, and only a stub.
    fn stub(&mut self, s: &Stub) {
        let id = format!("{}#{}", s.declared_in, s.name);
        let mut sym = self.base(id, Kind::Class, &s.name, Facts::stub(), None);
        if sym.visibility == Visibility::Public {
            sym.visibility = Visibility::Internal;
        }
        let mut ext = Ext::new(&mut sym);
        ext.exported(false);
        ext.declared_in(&s.declared_in);
        self.out.push(sym);
    }
}
