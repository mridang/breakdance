//! The typed page model: what a mkdocstrings-python object is once read. Each object keeps its
//! name, labels, docstring, the fields its kind carries and its members keyed by name. Annotations
//! and defaults stay text.

use crate::base::html::Entry;
use anyhow::{Result, bail};
use std::collections::BTreeMap;

/// The signature a page entry carries, as the dialect reads it: a callable's parameters and return
/// type, or an attribute's annotation and value.
#[derive(Default)]
pub(super) struct PySig {
    /// The parameters of a callable, in declaration order.
    pub(super) params: Vec<Parameter>,
    /// The return type of a callable, or of a property.
    pub(super) returns: Option<String>,
    /// The annotation of an attribute.
    pub(super) annotation: Option<String>,
    /// The value of an attribute.
    pub(super) value: Option<String>,
}

/// The kind of a parameter, as a rendered signature marks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ArgKind {
    /// A parameter that can be passed by position or by keyword.
    PositionalOrKeyword,
    /// A parameter before the `/` marker, passed only by position.
    PositionalOnly,
    /// A parameter after the `*` marker, passed only by keyword.
    KeywordOnly,
    /// A `*args` parameter.
    VariadicPositional,
    /// A `**kwargs` parameter.
    VariadicKeyword,
}

impl ArgKind {
    /// The name the adapter records for this kind in a symbol's `ext`.
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::PositionalOrKeyword => "positional or keyword",
            Self::PositionalOnly => "positional-only",
            Self::KeywordOnly => "keyword-only",
            Self::VariadicPositional => "variadic positional",
            Self::VariadicKeyword => "variadic keyword",
        }
    }
}

/// One parameter of a rendered signature. Its annotation and default stay text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Parameter {
    /// The parameter's name, without its `*` or `**` marker.
    pub(super) name: String,
    /// How the parameter is passed.
    pub(super) kind: ArgKind,
    /// The annotation as written, when the signature gives one.
    pub(super) annotation: Option<String>,
    /// The default as written, when the signature gives one.
    pub(super) default: Option<String>,
}

/// What an object is, with the fields its kind carries.
pub(super) enum Item {
    /// A module.
    Module,
    /// A class, with the bases it names as written.
    Class {
        /// The base classes, as the page writes them.
        bases: Vec<String>,
    },
    /// A function, method, constructor or property.
    Function {
        /// The parameters, with the receiver first when the object is a method.
        parameters: Vec<Parameter>,
        /// The return type as written, if any.
        returns: Option<String>,
    },
    /// A module or class attribute.
    Attribute {
        /// The annotation as written, if any.
        annotation: Option<String>,
        /// The value as written, if any.
        value: Option<String>,
    },
}

impl Item {
    /// The item a placed entry of a known kind becomes.
    fn from_entry(e: &Entry<PySig>) -> Result<Self> {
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
    pub(super) fn kind_name(&self) -> &'static str {
        match self {
            Item::Module => "module",
            Item::Class { .. } => "class",
            Item::Function { .. } => "function",
            Item::Attribute { .. } => "attribute",
        }
    }

    /// The bases a class names, as written. Other items have none.
    pub(super) fn bases(&self) -> &[String] {
        match self {
            Item::Class { bases } => bases,
            _ => &[],
        }
    }
}

/// One object read from a page.
pub(super) struct Object {
    /// The last segment of the object's dotted path.
    pub(super) name: String,
    /// The labels the page gives the object (`property`, `classmethod`, ...).
    pub(super) labels: Vec<String>,
    /// The docstring as rendered text, if the object has one.
    pub(super) docs: Option<String>,
    /// What the object is, with the fields its kind carries.
    pub(super) item: Item,
    /// Members keyed by name. A name read twice keeps the later entry.
    pub(super) members: BTreeMap<String, Object>,
}

impl Object {
    /// The typed object for one placed entry, with its members converted the same way.
    pub(super) fn from_entry(e: &Entry<PySig>) -> Result<Self> {
        let item = Item::from_entry(e)?;
        let named: BTreeMap<&str, &Entry<PySig>> =
            e.members.iter().map(|c| (c.name.as_str(), c)).collect();
        let members = named
            .into_iter()
            .map(|(n, c)| Ok((n.to_string(), Object::from_entry(c)?)))
            .collect::<Result<_>>()?;
        Ok(Object {
            name: e.name.clone(),
            labels: e.labels.clone(),
            docs: e.docs.clone(),
            item,
            members,
        })
    }

    /// Whether the object carries `label`.
    pub(super) fn has_label(&self, label: &str) -> bool {
        self.labels.iter().any(|l| l == label)
    }
}
