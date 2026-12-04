//! An associated type of a trait or impl, from its declaration text.

use super::draft::Draft;
use super::scope::Scope;
use super::text::Text;
use crate::model::{Kind, Symbol};

/// The declaration text of an associated type (`type Item: Clone + Debug = u8;`).
pub(crate) struct AssocType<'s>(pub(crate) &'s str);

impl AssocType<'_> {
    /// The draft at `path`: its bounds, or its aliased type when it has `=`.
    pub(crate) fn draft(&self, path: &str, sc: &Scope<'_>) -> Draft {
        let body = self
            .0
            .trim_start_matches("type ")
            .trim_end_matches(';')
            .trim();
        let name = Text(body).ident();
        let after = body[name.len()..].trim_start();
        let mut draft = Draft::new(Symbol::new(
            format!("{path}::{name}"),
            Kind::TypeAlias,
            name,
        ));
        if let Some(b) = after.strip_prefix(':') {
            draft.extras.assoc_bounds = Some(Text(b).split_top('+'));
        } else if let Some(t) = after.strip_prefix('=') {
            draft.symbol.ty = Some(sc.type_ref(t.trim()));
        }
        draft
    }
}
