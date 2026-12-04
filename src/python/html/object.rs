//! The typed object one placed entry becomes: its name, labels, docstring, the fields its kind
//! carries, and its members keyed by name.

use super::dialect::PySig;
use super::params::Parameter;
use crate::base::html::Entry;
use anyhow::{Result, bail};
use std::collections::BTreeMap;

/// One object read from a page.
pub(in crate::python) struct Object {
    pub(in crate::python) name: String,
    pub(in crate::python) labels: Vec<String>,
    pub(in crate::python) docs: Option<String>,
    pub(in crate::python) item: Item,
    /// Members keyed by name. A name read twice keeps the later entry.
    pub(in crate::python) members: BTreeMap<String, Object>,
}

/// What an object is, with the fields its kind carries.
pub(in crate::python) enum Item {
    Module,
    Class {
        bases: Vec<String>,
    },
    Function {
        parameters: Vec<Parameter>,
        returns: Option<String>,
    },
    Attribute {
        annotation: Option<String>,
        value: Option<String>,
    },
}

impl Item {
    /// The kind's name, as the page's layout names it.
    pub(in crate::python) fn kind_name(&self) -> &'static str {
        match self {
            Item::Module => "module",
            Item::Class { .. } => "class",
            Item::Function { .. } => "function",
            Item::Attribute { .. } => "attribute",
        }
    }
}

/// The typed object for one placed entry, with its members converted the same way.
pub(super) fn to_object(e: &Entry<PySig>) -> Result<Object> {
    let item = match e.kind {
        "module" => Item::Module,
        "class" => Item::Class {
            bases: e.bases.clone(),
        },
        "function" => Item::Function {
            parameters: e.sig.params.clone(),
            returns: e.sig.returns.clone(),
        },
        "attribute" => Item::Attribute {
            annotation: e.sig.annotation.clone(),
            value: e.sig.value.clone(),
        },
        other => bail!("python page object `{}` has unknown kind `{other}`", e.path),
    };
    let named: BTreeMap<&str, &Entry<PySig>> =
        e.members.iter().map(|c| (c.name.as_str(), c)).collect();
    let members = named
        .into_iter()
        .map(|(n, c)| Ok((n.to_string(), to_object(c)?)))
        .collect::<Result<_>>()?;
    Ok(Object {
        name: e.name.clone(),
        labels: e.labels.clone(),
        docs: e.docs.clone(),
        item,
        members,
    })
}
