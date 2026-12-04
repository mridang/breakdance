//! The top-level functions, getters, setters and variables of the entry library.

use super::builder::Builder;
use super::ext::Ext;
use crate::languages::dart::package::Package;
use crate::model::Kind;

impl Builder {
    /// Adds the top-level functions, each under its exported name.
    pub(super) fn functions(&mut self, pkg: &Package) {
        for f in &pkg.functions {
            let mut sym = self.callable(self.ctx.top_id(&f.name), Kind::Function, f, None);
            sym.modifiers.retain(|m| m != "static");
            if let Some(dl) = &f.sig.declared_in {
                Ext::new(&mut sym).declared_in(dl);
            }
            self.out.push(sym);
        }
    }

    /// Adds the top-level getters and setters. A setter is keyed with a trailing `=`.
    pub(super) fn accessors(&mut self, pkg: &Package) {
        for (list, set) in [(&pkg.getters, false), (&pkg.setters, true)] {
            for g in list {
                let top = self.ctx.top_id(&g.name);
                let id = if set { format!("{top}=") } else { top };
                let mut sym = self.callable(id, Kind::Property, g, None);
                sym.modifiers.retain(|m| m != "static");
                sym.modifiers.push(if set { "set" } else { "get" }.into());
                sym.ty = if set {
                    sym.signature
                        .as_ref()
                        .and_then(|x| x.params.first())
                        .and_then(|p| p.ty.clone())
                } else {
                    sym.signature.as_ref().and_then(|x| x.returns.clone())
                };
                let mut ext = Ext::new(&mut sym);
                ext.top_level_variable();
                if let Some(dl) = &g.sig.declared_in {
                    ext.declared_in(dl);
                }
                self.out.push(sym);
            }
        }
    }

    /// Adds the top-level variables of the library, as fields of the library.
    pub(super) fn variables(&mut self, pkg: &Package) {
        for v in &pkg.variables {
            let mut sym = self.field(self.ctx.top_id(&v.name), v, None, true);
            if let Some(dl) = &v.sig.declared_in {
                Ext::new(&mut sym).declared_in(dl);
            }
            self.out.push(sym);
        }
    }
}
