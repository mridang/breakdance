//! The kind of a type a javadoc class page declares.

/// The kind of a declared type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TypeKind {
    #[default]
    Class,
    Interface,
    Enum,
    Record,
    AnnotationType,
}

impl TypeKind {
    /// The kind name the records carry.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Class => "CLASS",
            Self::Interface => "INTERFACE",
            Self::Enum => "ENUM",
            Self::Record => "RECORD",
            Self::AnnotationType => "ANNOTATION_TYPE",
        }
    }

    /// Whether the type is an interface or an annotation type, whose members are abstract.
    pub(crate) fn is_interface(self) -> bool {
        matches!(self, Self::Interface | Self::AnnotationType)
    }
}
