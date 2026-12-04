//! One parameter of a function or method as the snapshot records it.

/// A parameter: its name and the type written for it, when the snapshot records one.
pub struct Parameter {
    name: String,
    written_type: Option<String>,
}

impl Parameter {
    /// Builds a parameter from its name and its written type.
    pub fn new(name: String, written_type: Option<String>) -> Self {
        Self { name, written_type }
    }

    /// The parameter name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The type as written, or `None` when the snapshot does not record one.
    pub fn written_type(&self) -> Option<&str> {
        self.written_type.as_deref()
    }
}
