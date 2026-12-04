//! How a parameter is passed.

/// Whether a parameter is positional or named, and whether it is required.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParamKind {
    RequiredPositional,
    OptionalPositional,
    RequiredNamed,
    OptionalNamed,
}

impl ParamKind {
    /// The name the parameter kind is written under.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::RequiredPositional => "requiredPositional",
            Self::OptionalPositional => "optionalPositional",
            Self::RequiredNamed => "requiredNamed",
            Self::OptionalNamed => "optionalNamed",
        }
    }
}

#[cfg(test)]
#[path = "param_kind.test.rs"]
mod tests;
