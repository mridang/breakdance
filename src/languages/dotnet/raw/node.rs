//! The DocFX raw node, syntax and language records built from the HTML pages.

use crate::languages::dotnet::raw::attrs::{RawAttr, TpId};
use crate::languages::dotnet::raw::types::{RawParam, RawReturn};

#[derive(Default)]
pub(crate) struct Node {
    pub(crate) uid: String,
    pub(crate) kind: String,
    /// The uid of the enclosing type, when the node has one.
    pub(crate) parent: Option<String>,
    /// The uid of the namespace, when the type names one.
    pub(crate) namespace: Option<String>,
    pub(crate) syntax: Option<Syntax>,
    pub(crate) children: Vec<Node>,
    pub(crate) attributes: Vec<RawAttr>,
    pub(crate) inheritance: Vec<String>,
    pub(crate) implements: Vec<String>,
    pub(crate) assemblies: Vec<String>,
    pub(crate) summary: Option<String>,
    pub(crate) is_extension_method: bool,
    /// Set for HTML input, which does not render enum member values.
    pub(crate) values_unrendered: bool,
}

#[derive(Default)]
pub(crate) struct Syntax {
    pub(crate) content: Vec<Lang>,
    pub(crate) parameters: Vec<RawParam>,
    pub(crate) ret: Option<RawReturn>,
    pub(crate) type_params: Vec<TpId>,
}

#[derive(Default, Clone)]
pub(crate) struct Lang {
    pub(crate) lang: String,
    pub(crate) value: String,
}

impl Lang {
    /// A C# declaration or type text.
    pub(crate) fn csharp(value: &str) -> Self {
        Self {
            lang: "csharp".into(),
            value: value.into(),
        }
    }
}
