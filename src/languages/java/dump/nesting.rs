//! Whether a type sits at the top level of its package or inside another type.

/// The nesting of a type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Nesting {
    #[default]
    TopLevel,
    Member,
}

impl Nesting {
    /// The nesting name the records carry.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::TopLevel => "TOP_LEVEL",
            Self::Member => "MEMBER",
        }
    }
}
