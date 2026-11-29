//! The DocFX raw node, syntax and language records read from the JSON.

use crate::dotnet::raw::attrs::{RawAttr, TpId};
use crate::dotnet::raw::types::{RawParam, RawReturn};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Node {
    pub(crate) uid: String,
    #[serde(rename = "type")]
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
    #[serde(rename = "isExtensionMethod")]
    pub(crate) is_extension_method: bool,
    /// Set for HTML input, which does not render enum member values.
    #[serde(skip)]
    pub(crate) values_unrendered: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Syntax {
    pub(crate) content: Vec<Lang>,
    pub(crate) parameters: Vec<RawParam>,
    #[serde(rename = "return")]
    pub(crate) ret: Option<RawReturn>,
    #[serde(rename = "typeParameters")]
    pub(crate) type_params: Vec<TpId>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub(crate) struct Lang {
    pub(crate) lang: String,
    pub(crate) value: String,
}
