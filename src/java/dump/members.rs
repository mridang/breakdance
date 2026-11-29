//! The member records of the javadoc JSON dump: a method, field, constant or record component,
//! and a parameter.

use super::types::JTypeParam;
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JParam {
    pub(crate) name: String,
    #[serde(rename = "type")]
    pub(crate) ty: String,
    #[serde(default)]
    pub(crate) annotations: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JMember {
    pub(crate) kind: String,
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) modifiers: Vec<String>,
    #[serde(default)]
    pub(crate) annotations: Vec<String>,
    #[serde(default)]
    pub(crate) deprecated: bool,
    pub(crate) doc: Option<String>,
    #[serde(default)]
    pub(crate) type_parameters: Vec<JTypeParam>,
    pub(crate) return_type: Option<String>,
    #[serde(default)]
    pub(crate) var_args: bool,
    pub(crate) default_value: Option<String>,
    #[serde(default)]
    pub(crate) parameters: Vec<JParam>,
    #[serde(default)]
    pub(crate) throws: Vec<String>,
    #[serde(rename = "type")]
    pub(crate) ty: Option<String>,
    pub(crate) constant_value: Option<String>,
}
