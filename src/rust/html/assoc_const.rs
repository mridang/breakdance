//! An associated constant of a trait or impl, from its declaration text.

use super::draft::Draft;
use super::scope::Scope;
use super::text::Text;
use crate::model::{Kind, Symbol};

/// The declaration text of an associated constant (`const N: usize = 3;`).
pub(crate) struct AssocConst<'s>(pub(crate) &'s str);

impl AssocConst<'_> {
    /// The draft at `path`: its type and, when given, its value.
    pub(crate) fn draft(&self, path: &str, sc: &Scope<'_>) -> Draft {
        let body = self
            .0
            .trim_start_matches("const ")
            .trim_end_matches(';')
            .trim();
        let name = Text(body).ident();
        let after = body[name.len()..].trim_start();
        let rest = after.strip_prefix(':').unwrap_or(after).trim();
        let (ty, value) = match Text(rest).find_top(" = ") {
            Some(i) => (rest[..i].trim(), Some(rest[i + 3..].trim().to_string())),
            None => (rest, None),
        };
        let mut draft = Draft::new(Symbol::new(format!("{path}::{name}"), Kind::Constant, name));
        if !ty.is_empty() {
            draft.symbol.ty = Some(sc.type_ref(ty));
        }
        draft.symbol.value = value;
        draft
    }
}
