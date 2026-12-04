//! The in-memory symbol and parameter records that the comparison rules read.

pub(crate) struct Symbol {
    pub(crate) qualified: String,
    pub(crate) kind: Option<String>,
    pub(crate) source_kind: String,
    pub(crate) value: Option<String>,
    pub(crate) type_text: Option<String>,
    pub(crate) callable: bool,
    pub(crate) alias: bool,
    pub(crate) returns: Option<String>,
    pub(crate) params: Vec<Param>,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
}

pub(crate) struct Param {
    pub(crate) position: i64,
    pub(crate) name: String,
    pub(crate) type_text: Option<String>,
}
