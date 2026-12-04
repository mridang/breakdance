//! The supertraits of a trait: the `: A + B` list after its name and the `Self:` bounds of its
//! where-clause. Rustdoc renders both, so either spelling gives the same `extends` entries.

use super::scope::Scope;
use super::text::Text;
use super::where_clause::WhereClause;
use crate::model::Supertype;

pub(crate) struct Supertraits<'s> {
    /// The declaration's text after the trait's name and generics.
    pub(crate) after: &'s str,
    pub(crate) wheres: &'s WhereClause,
}

impl Supertraits<'_> {
    /// Appends the supertraits not already in `out`, in order.
    pub(crate) fn read(&self, sc: &Scope<'_>, out: &mut Vec<Supertype>) {
        let mut texts = match self.after.strip_prefix(':') {
            Some(body) => Text(body.split('{').next().unwrap_or("")).split_top('+'),
            None => vec![],
        };
        for (lhs, bounds) in self.wheres.pairs() {
            if lhs == "Self" {
                texts.extend(bounds);
            }
        }
        for t in texts.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
            let ty = sc.type_ref(t);
            if !out.iter().any(|s| s.ty.text == ty.text) {
                out.push(Supertype {
                    relation: "extends".into(),
                    ty,
                });
            }
        }
    }
}
