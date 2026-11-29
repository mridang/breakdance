//! The RBS declarations of the dump: each declaration and its members.

use serde::Deserialize;

#[derive(Deserialize, Default)]
pub(crate) struct RDecl {
    pub(crate) kind: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) file: Option<String>,
    pub(crate) error: Option<String>,
    pub(crate) superclass: Option<String>,
    #[serde(default)]
    pub(crate) type_params: Vec<String>,
    #[serde(default)]
    pub(crate) members: Vec<RMember>,
    #[serde(rename = "type")]
    pub(crate) ty: Option<String>,
}

#[derive(Deserialize, Default)]
pub(crate) struct RMember {
    pub(crate) member: String,
    pub(crate) name: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) visibility: Option<String>,
    #[serde(default)]
    pub(crate) overloads: Vec<String>,
    #[serde(default)]
    pub(crate) deprecated: bool,
    #[serde(rename = "type")]
    pub(crate) ty: Option<String>,
    pub(crate) old: Option<String>,
}
