//! A dependency crate whose types must not leak through the library API.

/// Header map of the dependency.
#[derive(Debug, Clone, Default)]
pub struct Headers {
    pub entries: Vec<(String, String)>,
}
