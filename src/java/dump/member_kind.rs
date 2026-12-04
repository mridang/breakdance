//! The kind of a member a javadoc class page declares.

/// The kind of a member: a method, constructor, field, enum constant or record component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum MemberKind {
    #[default]
    Method,
    Constructor,
    Field,
    EnumConstant,
    RecordComponent,
}

impl MemberKind {
    /// The kind name the records carry.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Method => "METHOD",
            Self::Constructor => "CONSTRUCTOR",
            Self::Field => "FIELD",
            Self::EnumConstant => "ENUM_CONSTANT",
            Self::RecordComponent => "RECORD_COMPONENT",
        }
    }
}
