//! Rustdoc HTML conversion of the `item_constant` item kind.

use super::*;
use crate::model::Symbol;

/// Fills the symbol of a `constant` item.
pub(crate) fn item_constant(page: &Page, decl: &str, base: &Scope<'_>, sym: &mut Symbol) {
    let rest = decl
        .split_once(&format!(" {}", page.name))
        .map(|x| x.1)
        .unwrap_or("");
    let body = rest.trim_start().trim_start_matches(':').trim_start();
    let (ty, value) = match find_top(body, " = ") {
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
        sym.ty = Some(type_ref(&ty, &base));
    }
    sym.value = value;
    if page.kind == "static" {
        sym.modifiers.push("static".into());
        if decl.contains("static mut") {
            sym.modifiers.push("mut".into());
        }
    }
}
