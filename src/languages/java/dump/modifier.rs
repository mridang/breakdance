//! One modifier word of a javadoc declaration, as a typed value.

/// A modifier word a declaration prints. Words the language does not define are kept as `Other`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Modifier {
    Public,
    Protected,
    Private,
    Abstract,
    Default,
    Static,
    Sealed,
    NonSealed,
    Final,
    Transient,
    Volatile,
    Synchronized,
    Native,
    Strictfp,
    Other(String),
}

/// The order javadoc prints modifiers in. Words not in it come last, in their own order.
const ORDER: [&str; 14] = [
    "public",
    "protected",
    "private",
    "abstract",
    "default",
    "static",
    "sealed",
    "non-sealed",
    "final",
    "transient",
    "volatile",
    "synchronized",
    "native",
    "strictfp",
];

impl Modifier {
    /// Reads one modifier word as javadoc prints it.
    pub(crate) fn from_word(word: &str) -> Self {
        match word {
            "public" => Self::Public,
            "protected" => Self::Protected,
            "private" => Self::Private,
            "abstract" => Self::Abstract,
            "default" => Self::Default,
            "static" => Self::Static,
            "sealed" => Self::Sealed,
            "non-sealed" => Self::NonSealed,
            "final" => Self::Final,
            "transient" => Self::Transient,
            "volatile" => Self::Volatile,
            "synchronized" => Self::Synchronized,
            "native" => Self::Native,
            "strictfp" => Self::Strictfp,
            other => Self::Other(other.to_string()),
        }
    }

    /// The word the modifier is printed as.
    pub(crate) fn word(&self) -> &str {
        match self {
            Self::Public => "public",
            Self::Protected => "protected",
            Self::Private => "private",
            Self::Abstract => "abstract",
            Self::Default => "default",
            Self::Static => "static",
            Self::Sealed => "sealed",
            Self::NonSealed => "non-sealed",
            Self::Final => "final",
            Self::Transient => "transient",
            Self::Volatile => "volatile",
            Self::Synchronized => "synchronized",
            Self::Native => "native",
            Self::Strictfp => "strictfp",
            Self::Other(word) => word,
        }
    }

    /// The position of the modifier in the printed order; unknown words come last.
    pub(crate) fn rank(&self) -> usize {
        ORDER
            .iter()
            .position(|o| *o == self.word())
            .unwrap_or(usize::MAX)
    }
}
