//! One parameter of a callable symbol, as the comparison rules read it.

/// A parameter of a function or method: its position, name, written type, and how it is passed.
#[derive(Clone)]
pub(crate) struct Param {
    position: i64,
    name: String,
    type_text: Option<String>,
    optional: bool,
    kind: String,
    default: Option<String>,
}

impl Param {
    /// Creates a parameter from the values its query row carries. It is required, has no kind
    /// and no default until `with_passing` says otherwise.
    pub(crate) fn new(position: i64, name: String, type_text: Option<String>) -> Self {
        Self {
            position,
            name,
            type_text,
            optional: false,
            kind: String::new(),
            default: None,
        }
    }

    /// The same parameter with how it is passed: whether a caller may leave it out, the parameter
    /// kind as the language spells it, and the written default value.
    pub(crate) fn with_passing(
        self,
        optional: bool,
        kind: String,
        default: Option<String>,
    ) -> Self {
        Self {
            optional,
            kind,
            default,
            ..self
        }
    }

    /// The zero-based position of the parameter in its signature.
    pub(crate) fn position(&self) -> i64 {
        self.position
    }

    /// The name of the parameter.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The written type of the parameter, when one is recorded.
    pub(crate) fn type_text(&self) -> Option<&str> {
        self.type_text.as_deref()
    }

    /// The written type of the parameter, or an empty string when none is recorded.
    pub(crate) fn written_type(&self) -> &str {
        self.type_text.as_deref().unwrap_or("")
    }

    /// Whether a caller may leave the parameter out.
    pub(crate) fn is_optional(&self) -> bool {
        self.optional
    }

    /// The parameter kind as the language spells it, such as `by_ref` or `variadic`.
    pub(crate) fn kind(&self) -> &str {
        &self.kind
    }

    /// The written default value, exactly as recorded, an empty one included.
    pub(crate) fn default_text(&self) -> Option<&str> {
        self.default.as_deref()
    }

    /// Whether the written type differs from the written type of `other`.
    pub(crate) fn type_differs_from(&self, other: &Param) -> bool {
        self.type_text != other.type_text
    }

    /// Whether both parameters write a default value and the two values differ.
    pub(crate) fn default_differs_from(&self, other: &Param) -> bool {
        matches!((&self.default, &other.default), (Some(a), Some(b)) if a != b)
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

#[cfg(test)]
#[path = "param.test.rs"]
mod tests;
