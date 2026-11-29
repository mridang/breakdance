//! The raw attribute, attribute argument and type parameter records.

use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct TpId {
    pub(crate) id: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct RawAttr {
    #[serde(rename = "type")]
    pub(crate) ty: String,
    pub(crate) arguments: Vec<AttrArg>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct AttrArg {
    pub(crate) value: Value,
}
