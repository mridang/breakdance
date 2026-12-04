//! The field and enum case symbols of a class-like declaration, and the top-level variables.

use super::builder::Builder;
use super::facts::Facts;
use crate::base::html::Entry;
use crate::languages::dart::package::Sig;
use crate::model::{Kind, Symbol};

impl Builder {
    /// The symbol of a field or variable. A `const` one is a constant; a top-level one is a
    /// variable.
    pub(super) fn field(
        &self,
        id: String,
        e: &Entry<Sig>,
        parent: Option<&str>,
        top: bool,
    ) -> Symbol {
        let f = e.sig.flags;
        let kind = match (top, f.is_const) {
            (true, true) => Kind::Constant,
            (true, false) => Kind::Variable,
            (false, true) if f.is_static => Kind::Constant,
            _ => Kind::Field,
        };
        let mut sym = self.base(id, kind, &e.name, Facts::member(e), parent);
        for (on, m) in [
            (f.is_static, "static"),
            (f.is_final, "final"),
            (f.is_const, "const"),
            (f.is_late, "late"),
        ] {
            if on {
                sym.modifiers.push(m.into());
            }
        }
        sym.ty = e.sig.ty.as_deref().map(|t| self.ctx.type_ref(t, None));
        sym.value = e.sig.init.clone();
        sym
    }

    /// The enum cases of an enum. Each is typed by the enum and takes the initializer of the field
    /// of its name, when the enum declares one.
    pub(super) fn enum_cases(
        &mut self,
        owner: &str,
        enum_name: &str,
        consts: &[&Entry<Sig>],
        fields: &[&Entry<Sig>],
    ) {
        for &c in consts {
            let field = fields.iter().find(|f| f.name == c.name).copied();
            let facts = Facts::member(field.unwrap_or(c));
            let mut sym = self.base(
                format!("{owner}.{}", c.name),
                Kind::EnumCase,
                &c.name,
                facts,
                Some(owner),
            );
            sym.ty = Some(self.ctx.type_ref(enum_name, Some(false)));
            sym.value = field.and_then(|f| f.sig.init.clone());
            self.out.push(sym);
        }
    }
}
