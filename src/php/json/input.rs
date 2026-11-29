//! Raw input shapes of the emitter document and of its class-like entries.

use crate::php::json::callables::*;
use crate::php::json::members::*;
use serde::Deserialize;

/// The top-level emitter document: the classes, the namespace functions and the tool name.
#[derive(Deserialize)]
pub(crate) struct Input {
    pub(crate) tool: Option<String>,
    pub(crate) classes: Option<Vec<Class>>,
    #[serde(default)]
    pub(crate) functions: Vec<Method>,
}

/// One class-like entry of the dump (class, interface, trait or enum), as the emitter writes it.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Class {
    pub(crate) name: String,
    pub(crate) kind: String,
    #[serde(rename = "abstract")]
    pub(crate) is_abstract: bool,
    #[serde(rename = "final")]
    pub(crate) is_final: bool,
    pub(crate) readonly: bool,
    pub(crate) file: Option<String>,
    pub(crate) extends: Option<String>,
    pub(crate) implements: Vec<String>,
    pub(crate) traits: Vec<String>,
    #[serde(rename = "docComment")]
    pub(crate) doc_comment: Option<String>,
    pub(crate) attributes: Vec<Attr>,
    pub(crate) deprecated: bool,
    #[serde(rename = "backingType")]
    pub(crate) backing_type: Option<Ty>,
    pub(crate) cases: Vec<Case>,
    pub(crate) constants: Vec<Const>,
    pub(crate) properties: Vec<Prop>,
    pub(crate) methods: Vec<Method>,
}
