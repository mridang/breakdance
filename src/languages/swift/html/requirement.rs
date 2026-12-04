//! Whether a protocol member must be implemented, from its requirement badge.

/// A protocol member's requirement.
#[derive(Clone, Copy)]
pub(super) enum Requirement {
    Required,
    Optional,
}

impl Requirement {
    /// The requirement a badge names, or `None` for any other text.
    pub(super) fn parse(text: &str) -> Option<Self> {
        match text {
            "Required" => Some(Self::Required),
            "Optional" => Some(Self::Optional),
            _ => None,
        }
    }

    /// The relationship kind the requirement is recorded as.
    pub(super) fn relationship(self) -> &'static str {
        match self {
            Self::Required => "requirementOf",
            Self::Optional => "optionalRequirementOf",
        }
    }
}
