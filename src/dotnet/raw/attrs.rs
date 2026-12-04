//! The raw attribute, attribute argument and type parameter records.

#[derive(Default)]
pub(crate) struct TpId {
    pub(crate) id: String,
}

#[derive(Default)]
pub(crate) struct RawAttr {
    pub(crate) ty: String,
    pub(crate) arguments: Vec<AttrArg>,
}

/// One attribute argument as its text: a string without its quotes, an enum by its member name.
#[derive(Default)]
pub(crate) struct AttrArg {
    pub(crate) value: String,
}
