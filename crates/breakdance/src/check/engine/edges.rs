//! Edge recording: each mention, generic argument and type reference becomes a node and edges.

use super::load::enum_text;
use crate::check::policy::Policy;
use crate::check::schema;
use crate::model::{Origin, Symbol, TypeRef};
use anyhow::Result;

pub(super) struct Edges<'a> {
    pub(super) tx: &'a rusqlite::Transaction<'a>,
    pub(super) policy: &'a Policy,
}

impl Edges<'_> {
    /// Records the node for a TypeRef and the edges to its generic arguments; returns its id.
    pub(super) fn type_node(&self, t: &TypeRef) -> Result<String> {
        let id = match &t.target {
            Some(target) => target.clone(),
            None => format!("ext:{}", t.text),
        };
        let allowed =
            t.origin == Origin::External && self.policy.allows(t.target.as_deref(), &t.text);
        schema::insert_node(self.tx, &id, &t.text, enum_text(&t.origin)?, allowed)?;
        for arg in &t.args {
            let arg_id = self.type_node(arg)?;
            schema::insert_edge(self.tx, &id, &arg_id, schema::KIND_ARG)?;
        }
        Ok(id)
    }
}

/// Top-level types a symbol names directly, in snapshot order.
pub(super) fn mentioned(s: &Symbol) -> Vec<&TypeRef> {
    let mut out: Vec<&TypeRef> = Vec::new();
    out.extend(s.ty.as_ref());
    if let Some(sig) = &s.signature {
        out.extend(sig.params.iter().filter_map(|p| p.ty.as_ref()));
        out.extend(sig.returns.as_ref());
        out.extend(sig.throws.iter());
    }
    out.extend(s.type_params.iter().flat_map(|tp| tp.bounds.iter()));
    out.extend(s.supertypes.iter().map(|st| &st.ty));
    out
}
