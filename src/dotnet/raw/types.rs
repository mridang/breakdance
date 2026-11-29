//! The raw parameter, return and type object records.

use crate::dotnet::raw::node::Lang;
use serde::Deserialize;

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub(crate) struct RawParam {
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) ty: Option<TypeObj>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct RawReturn {
    #[serde(rename = "type")]
    pub(crate) ty: Option<TypeObj>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub(crate) struct TypeObj {
    pub(crate) uid: String,
    #[serde(rename = "fullName")]
    pub(crate) full_name: Vec<Lang>,
}
