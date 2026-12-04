//! What a page object is, with the fields its kind carries.

use super::parameter::Parameter;
use super::py_sig::PySig;
use crate::base::html::Entry;
use anyhow::{Result, bail};

/// What an object is, with the fields its kind carries.
pub(in crate::languages::python) enum Item {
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
    /// The item a placed entry of a known kind becomes.
    pub(super) fn from_entry(e: &Entry<PySig>) -> Result<Self> {
        Ok(match e.kind {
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
        })
    }

    /// The kind's name, as the page's layout names it.
    pub(in crate::languages::python) fn kind_name(&self) -> &'static str {
        match self {
            Item::Module => "module",
            Item::Class { .. } => "class",
            Item::Function { .. } => "function",
            Item::Attribute { .. } => "attribute",
        }
    }

    /// The bases a class names, as written. Other items have none.
    pub(in crate::languages::python) fn bases(&self) -> &[String] {
        match self {
            Item::Class { bases } => bases,
            _ => &[],
        }
    }
}
