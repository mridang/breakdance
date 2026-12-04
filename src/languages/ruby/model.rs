//! The Ruby page model: the typed values the YARD page readers produce and the converter reads. An
//! object read from a page is an `Entry` whose signature is `RbSig`, the Ruby fields the shared
//! entry has no slot for.

use crate::base::html::Entry;

/// A member's visibility as YARD words it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Access {
    /// `public`.
    Public,
    /// `protected`.
    Protected,
    /// `private`.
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
    /// An instance member, the default.
    #[default]
    Instance,
    /// A member of the class itself.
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
    /// The name as written, with its `*`, `**`, `&` or `:` prefix or suffix.
    pub(crate) name: String,
    /// The default value as written, when the parameter has one.
    pub(crate) default: Option<String>,
}

/// A YARD tag: its name, the name it applies to, its types and its text.
#[derive(Default, Clone)]
pub(crate) struct Tag {
    /// The tag name, such as `param`, `return` or `deprecated`.
    pub(crate) tag: Option<String>,
    /// The parameter or item the tag names.
    pub(crate) name: Option<String>,
    /// The YARD types the tag lists.
    pub(crate) types: Option<Vec<String>>,
    /// The text of the tag.
    pub(crate) text: Option<String>,
}

/// The Ruby fields of an entry. Which ones apply depends on the entry's kind: a class or module
/// has `extends` and `inherits`, a method has `params` and `aliases`, an attribute has `read` and
/// `write`, a constant has `value`.
#[derive(Default, Clone)]
pub(crate) struct RbSig {
    /// The visibility the page states, when it states one.
    pub(crate) visibility: Option<Access>,
    /// Whether the page marks the member deprecated.
    pub(crate) deprecated: bool,
    /// The tags of the member's documentation.
    pub(crate) tags: Vec<Tag>,
    /// The file the member is defined in, as `File 'x.rb'` names it.
    pub(crate) file: Option<String>,
    /// The line the member is defined on.
    pub(crate) line: Option<u64>,
    /// Whether the member is an instance or a class member.
    pub(crate) scope: Scope,
    /// The parameters of a method, in order.
    pub(crate) params: Vec<YParam>,
    /// The names a method is also listed under.
    pub(crate) aliases: Vec<String>,
    /// True for the reader or writer an `attr_*` declaration creates.
    pub(crate) accessor: bool,
    /// True for a member the page lists with its own heading.
    pub(crate) explicit: bool,
    /// True when an attribute has a reader.
    pub(crate) read: bool,
    /// True when an attribute has a writer.
    pub(crate) write: bool,
    /// The value of a constant, as written.
    pub(crate) value: Option<String>,
    /// The modules a class or module extends.
    pub(crate) extends: Vec<String>,
    /// True when the page names a superclass, which is then the first base.
    pub(crate) inherits: bool,
}

/// The objects read from YARD HTML pages, with the YARD version the pages name.
pub(crate) struct Input {
    /// The YARD version the first page that names one was written by.
    pub(crate) yard_version: Option<String>,
    /// The class and module objects of the pages, in page order.
    pub(crate) yard: Vec<Entry<RbSig>>,
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "model.test.rs"]
mod tests;
