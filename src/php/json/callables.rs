//! Raw input shapes of callables: properties, methods and their parameters, as the emitter writes
//! them.

use crate::php::json::members::*;
use serde::Deserialize;
use serde_json::Value;

/// One property of the dump, as the emitter writes it.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Prop {
    pub(crate) name: String,
    pub(crate) visibility: String,
    #[serde(rename = "static")]
    pub(crate) is_static: bool,
    pub(crate) readonly: bool,
    pub(crate) promoted: bool,
    #[serde(rename = "type")]
    pub(crate) ty: Option<Ty>,
    #[serde(rename = "hasDefault")]
    pub(crate) has_default: bool,
    pub(crate) default: Value,
    #[serde(rename = "docComment")]
    pub(crate) doc_comment: Option<String>,
    pub(crate) deprecated: bool,
    pub(crate) attributes: Vec<Attr>,
}

/// One method or namespace-level function of the dump, as the emitter writes it.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Method {
    pub(crate) name: String,
    pub(crate) visibility: String,
    #[serde(rename = "static")]
    pub(crate) is_static: bool,
    #[serde(rename = "abstract")]
    pub(crate) is_abstract: bool,
    #[serde(rename = "final")]
    pub(crate) is_final: bool,
    #[serde(rename = "returnByRef")]
    pub(crate) return_by_ref: bool,
    #[serde(rename = "returnType")]
    pub(crate) return_type: Option<Ty>,
    pub(crate) parameters: Vec<Parameter>,
    #[serde(rename = "docComment")]
    pub(crate) doc_comment: Option<String>,
    pub(crate) deprecated: bool,
    pub(crate) attributes: Vec<Attr>,
    pub(crate) line: Option<u64>,
    pub(crate) synthetic: bool,
}

/// One parameter of a method or function of the dump.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Parameter {
    pub(crate) name: String,
    pub(crate) position: Option<u64>,
    #[serde(rename = "type")]
    pub(crate) ty: Option<Ty>,
    pub(crate) optional: bool,
    pub(crate) variadic: bool,
    #[serde(rename = "byRef")]
    pub(crate) by_ref: bool,
    pub(crate) promoted: bool,
    pub(crate) default: Option<Value>,
    pub(crate) attributes: Vec<Attr>,
}
