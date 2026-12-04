//! The symbol every entry shares: its id, kind, name, annotations, docs, deprecation and
//! visibility.

use super::annotations::Annotations;
use super::builder::Builder;
use super::docs::Docs;
use super::ext::Ext;
use super::facts::Facts;
use crate::model::{Kind, Symbol, Visibility};

impl Builder {
    /// Fills the fields every symbol shares from the facts of its entry, with its parent.
    pub(super) fn base(
        &self,
        id: String,
        kind: Kind,
        name: &str,
        facts: Facts,
        parent: Option<&str>,
    ) -> Symbol {
        let mut sym = Symbol::new(id, kind, name);
        sym.parent = parent.map(String::from);
        let ann = Annotations::new(&facts.annotations);
        sym.docs = facts.doc.as_deref().and_then(|d| Docs::new(d).strip());
        sym.deprecated = ann.deprecation(facts.deprecated);
        sym.internal = ann.is_internal();
        sym.visibility = if name.split('.').any(|p| p.starts_with('_')) {
            Visibility::Private
        } else if ann.is_protected() {
            Visibility::Protected
        } else {
            Visibility::Public
        };
        sym.annotations = facts.annotations;
        let mut ext = Ext::new(&mut sym);
        if let Some(d) = &facts.doc {
            ext.doc(d);
        }
        if let Some(i) = &facts.initializer {
            ext.initializer(i);
        }
        if let Some(k) = facts.decl_kind {
            ext.kind(k);
        }
        sym
    }
}
