//! The class records of the javadoc JSON dump: a type, and the type parameters it declares.

use super::members::JMember;
use serde::Deserialize;

#[derive(Deserialize, Default)]
pub(crate) struct JTypeParam {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) bounds: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JType {
    pub(crate) kind: String,
    pub(crate) qualified_name: String,
    #[serde(default)]
    pub(crate) nesting: String,
    #[serde(default)]
    pub(crate) modifiers: Vec<String>,
    #[serde(default)]
    pub(crate) annotations: Vec<String>,
    #[serde(default)]
    pub(crate) deprecated: bool,
    pub(crate) doc: Option<String>,
    #[serde(default)]
    pub(crate) type_parameters: Vec<JTypeParam>,
    pub(crate) superclass: Option<String>,
    #[serde(default)]
    pub(crate) interfaces: Vec<String>,
    #[serde(default)]
    pub(crate) permits: Vec<String>,
    #[serde(default)]
    pub(crate) members: Vec<JMember>,
}
