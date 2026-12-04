//! A `constant` or `static` item: its type and value, read from its declaration text.

use super::item_kind::ItemKind;
use super::scope::Scope;
use super::text::Text;
use crate::model::Symbol;

/// The declaration of a constant or static item named `name`.
pub(crate) struct ConstItem<'d> {
    pub(crate) kind: ItemKind,
    pub(crate) name: &'d str,
    pub(crate) decl: &'d str,
}

impl ConstItem<'_> {
    /// Sets the type and value of the symbol; a static records `static` and, when it is one,
    /// `mut`.
    pub(crate) fn fill(&self, scope: &Scope<'_>, sym: &mut Symbol) {
        let rest = self
            .decl
            .split_once(&format!(" {}", self.name))
            .map(|x| x.1)
            .unwrap_or("");
        let body = rest.trim_start().trim_start_matches(':').trim_start();
        let (ty, value) = match Text(body).find_top(" = ") {
            Some(i) => (
                body[..i].trim().to_string(),
                Some(
                    body[i + 3..]
                        .trim()
                        .trim_end_matches(';')
                        .trim()
                        .to_string(),
                ),
            ),
            None => (body.trim().trim_end_matches(';').trim().to_string(), None),
        };
        if !ty.is_empty() {
            sym.ty = Some(scope.type_ref(&ty));
        }
        sym.value = value;
        if self.kind == ItemKind::Static {
            sym.modifiers.push("static".into());
            if self.decl.contains("static mut") {
                sym.modifiers.push("mut".into());
            }
        }
    }
}
