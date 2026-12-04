//! The Ruby-specific part of an object read from a YARD page: what the shared entry has no slot
//! for.

use super::Tag;

/// A member's visibility as YARD words it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Access {
    Public,
    Protected,
    Private,
}

impl Access {
    /// The word YARD uses for it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Protected => "protected",
            Self::Private => "private",
        }
    }

    /// The visibility a word names, or none for any other word.
    pub(crate) fn parse(word: &str) -> Option<Self> {
        [Self::Public, Self::Protected, Self::Private]
            .into_iter()
            .find(|a| a.word() == word)
    }
}

/// Whether a member belongs to the instances or to the class itself.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Scope {
    #[default]
    Instance,
    Class,
}

impl Scope {
    /// The word YARD uses for it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Instance => "instance",
            Self::Class => "class",
        }
    }
}

/// A method parameter in YARD's spelling: its name with any prefix, and its default.
#[derive(Default, Clone)]
pub(crate) struct YParam {
    pub(crate) name: String,
    pub(crate) default: Option<String>,
}

/// The Ruby fields of an entry. Which ones apply depends on the entry's kind: a class or module
/// has `extends` and `inherits`, a method has `params` and `aliases`, an attribute has `read` and
/// `write`, a constant has `value`.
#[derive(Default, Clone)]
pub(crate) struct RbSig {
    pub(crate) visibility: Option<Access>,
    pub(crate) deprecated: bool,
    pub(crate) tags: Vec<Tag>,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<u64>,
    pub(crate) scope: Scope,
    pub(crate) params: Vec<YParam>,
    pub(crate) aliases: Vec<String>,
    pub(crate) accessor: bool,
    pub(crate) explicit: bool,
    pub(crate) read: bool,
    pub(crate) write: bool,
    pub(crate) value: Option<String>,
    pub(crate) extends: Vec<String>,
    pub(crate) inherits: bool,
}

#[cfg(test)]
#[path = "sig.test.rs"]
mod tests;
