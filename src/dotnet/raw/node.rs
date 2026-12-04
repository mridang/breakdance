//! The DocFX raw node, syntax and language records built from the HTML pages.

use crate::dotnet::raw::attrs::{RawAttr, TpId};
use crate::dotnet::raw::types::{RawParam, RawReturn};
use serde_json::Value;

#[derive(Default)]
pub(crate) struct Node {
    pub(crate) uid: String,
    pub(crate) kind: String,
    pub(crate) parent: Value,
    pub(crate) namespace: Value,
    pub(crate) syntax: Option<Syntax>,
    pub(crate) children: Vec<Node>,
    pub(crate) attributes: Vec<RawAttr>,
    pub(crate) inheritance: Vec<Value>,
    pub(crate) implements: Vec<Value>,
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
