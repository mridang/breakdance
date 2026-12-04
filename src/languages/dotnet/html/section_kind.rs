//! The member kinds a DocFX section heading introduces.

/// A member section of a type page, named by the heading id DocFX gives it.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SectionKind {
    Constructor,
    Method,
    Property,
    Field,
    Event,
    Operator,
}

impl SectionKind {
    /// The section a heading id names; other headings open no member section.
    pub(crate) fn of(id: &str) -> Option<Self> {
        Some(match id {
            "constructors" => Self::Constructor,
            "methods" => Self::Method,
            "properties" => Self::Property,
            "fields" => Self::Field,
            "events" => Self::Event,
            "operators" => Self::Operator,
            _ => return None,
        })
    }

    /// The member kind the section holds, as the shared model names it.
    pub(crate) fn kind(self) -> &'static str {
        match self {
            Self::Constructor => "constructor",
            Self::Method => "method",
            Self::Property => "property",
            Self::Field => "field",
            Self::Event => "event",
            Self::Operator => "operator",
        }
    }
}
