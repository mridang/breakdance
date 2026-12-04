//! What a member page says about its source: the owner, the leading annotations and `factory`.

/// The source a member page declares for a member of `owner`.
pub(crate) struct DeclSource {
    pub(crate) owner: String,
    pub(crate) annotations: Vec<String>,
    pub(crate) factory: bool,
}
