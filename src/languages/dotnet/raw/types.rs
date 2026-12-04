//! The raw parameter, return and type object records.

use crate::languages::dotnet::raw::node::Lang;

#[derive(Default, Clone)]
pub(crate) struct RawParam {
    pub(crate) id: String,
    pub(crate) ty: Option<TypeObj>,
}

#[derive(Default)]
pub(crate) struct RawReturn {
    pub(crate) ty: Option<TypeObj>,
}

#[derive(Default, Clone)]
pub(crate) struct TypeObj {
    pub(crate) uid: String,
    pub(crate) full_name: Vec<Lang>,
}
