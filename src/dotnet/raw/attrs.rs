//! The raw attribute, attribute argument and type parameter records.

use serde_json::Value;

#[derive(Default)]
pub(crate) struct TpId {
    pub(crate) id: String,
}

#[derive(Default)]
pub(crate) struct RawAttr {
    pub(crate) ty: String,
    pub(crate) arguments: Vec<AttrArg>,
}

#[derive(Default)]
pub(crate) struct AttrArg {
    pub(crate) value: Value,
}
