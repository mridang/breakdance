//! One parameter of a callable symbol, as the comparison rules read it.

/// A parameter of a function or method: its position, name and written type.
#[derive(Clone)]
pub(crate) struct Param {
    position: i64,
    name: String,
    type_text: Option<String>,
}

impl Param {
    /// Creates a parameter from the values its query row carries.
    pub(crate) fn new(position: i64, name: String, type_text: Option<String>) -> Self {
        Self {
            position,
            name,
            type_text,
        }
    }

    /// The zero-based position of the parameter in its signature.
    pub(crate) fn position(&self) -> i64 {
        self.position
    }

    /// The written type of the parameter, or an empty string when none is recorded.
    pub(crate) fn written_type(&self) -> &str {
        self.type_text.as_deref().unwrap_or("")
    }

    /// Whether the written type differs from the written type of `other`.
    pub(crate) fn type_differs_from(&self, other: &Param) -> bool {
        self.type_text != other.type_text
    }

    /// Describes the parameter as `name: type`, the way findings list it.
    pub(crate) fn describe(&self) -> String {
        format!("{}: {}", self.name, self.written_type())
    }

    /// Describes the change of this parameter's type to the type of `counterpart`.
    pub(crate) fn change_detail(&self, counterpart: &Param) -> String {
        format!(
            "{}: {} -> {}",
            self.name,
            self.written_type(),
            counterpart.written_type()
        )
    }
}
