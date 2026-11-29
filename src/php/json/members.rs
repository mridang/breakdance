//! Raw input shapes of members: attributes, native types, enum cases and constants.

use serde::Deserialize;
use serde_json::Value;

/// One attribute of a declaration: its name and its raw argument value.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Attr {
    pub(crate) name: String,
    pub(crate) args: Value,
}

/// A native type node of the dump: its text, kind and nullable flag.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Ty {
    #[serde(rename = "type")]
    pub(crate) text: String,
    pub(crate) kind: Option<String>,
    pub(crate) nullable: bool,
}

/// One enum case of the dump, with its backing value.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Case {
    pub(crate) name: String,
    pub(crate) value: Value,
}

/// One class constant of the dump, as the emitter writes it.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Const {
    pub(crate) name: String,
    pub(crate) visibility: String,
    #[serde(rename = "final")]
    pub(crate) is_final: bool,
    #[serde(rename = "type")]
    pub(crate) ty: Option<Ty>,
    pub(crate) value: Value,
    #[serde(rename = "docComment")]
    pub(crate) doc_comment: Option<String>,
    pub(crate) deprecated: bool,
    pub(crate) attributes: Vec<Attr>,
}
