//! The kind of a member row on a `dart doc` page, read from its section and its arrow mark, and the
//! entries a row of each kind derives.

use crate::languages::dart::package::Kind;

/// The kind of a summary row. A `Pair` is a getter and setter the summary shows as one `↔` row.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum MemberKind {
    Constructor,
    Method,
    Getter,
    Setter,
    Pair,
    Field,
    Constant,
}

impl MemberKind {
    /// The kind of a summary row in section `sec`. A property is read from its arrow mark (`→`
    /// read-only, `←` write-only, `↔` a getter and setter pair) and from what its member page
    /// declares: a field with the `final` badge stays a field, and a read-only row with no declared
    /// getter is a field.
    pub(crate) fn of(
        sec: &str,
        feats: &[String],
        arrow: Option<char>,
        decl_known: bool,
        declares_get: bool,
    ) -> Self {
        match sec {
            "constructors" => Self::Constructor,
            "constants" | "values" => Self::Constant,
            s if s.ends_with("properties") => {
                if feats.iter().any(|f| f == "final") {
                    Self::Field
                } else if arrow == Some('\u{2190}') || feats.iter().any(|f| f == "no getter") {
                    Self::Setter
                } else if arrow == Some('\u{2194}') {
                    if declares_get {
                        Self::Pair
                    } else {
                        Self::Field
                    }
                } else if arrow == Some('\u{2192}') && (!decl_known || declares_get) {
                    Self::Getter
                } else {
                    Self::Field
                }
            }
            _ => Self::Method,
        }
    }

    /// The kind of the entry a library-level row becomes.
    pub(crate) fn library_kind(self) -> Kind {
        match self {
            Self::Method => Kind::Function,
            Self::Getter | Self::Pair => Kind::Getter,
            Self::Setter => Kind::Setter,
            _ => Kind::Variable,
        }
    }

    /// The kind of the entry a declaration's row becomes. A constant of an enum that is typed by
    /// the enum itself is an enum constant; any other constant is a field.
    pub(crate) fn declaration_kind(self, enum_value: bool) -> Kind {
        match self {
            Self::Constructor => Kind::Constructor,
            Self::Method => Kind::Method,
            Self::Getter | Self::Pair => Kind::Getter,
            Self::Setter => Kind::Setter,
            Self::Field => Kind::Field,
            Self::Constant if enum_value => Kind::EnumConstant,
            Self::Constant => Kind::Field,
        }
    }
}

#[cfg(test)]
#[path = "member_kind.test.rs"]
mod tests;
