//! What a rule found before it becomes a finding: the symbol, its kind word, its location and the
//! placeholder values.

/// What a rule found before it becomes a `Finding`.
pub(crate) struct Hit {
    pub(crate) symbol: String,
    pub(crate) kind: String,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
    pub(crate) extra: Vec<(&'static str, String)>,
}
