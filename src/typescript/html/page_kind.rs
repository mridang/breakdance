//! The declaration kinds a TypeDoc page title can announce.

/// The kind a page's title announces: `Class Store<T>`, `Function run`, `Type Alias Pair`...
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PageKind {
    Class,
    Interface,
    Enum,
    Function,
    Variable,
    TypeAlias,
    Namespace,
    Module,
}

impl PageKind {
    /// The words each kind's title starts with.
    const WORDS: &'static [(&'static str, PageKind)] = &[
        ("Type Alias ", PageKind::TypeAlias),
        ("Class ", PageKind::Class),
        ("Interface ", PageKind::Interface),
        ("Enumeration ", PageKind::Enum),
        ("Function ", PageKind::Function),
        ("Variable ", PageKind::Variable),
        ("Namespace ", PageKind::Namespace),
        ("Module ", PageKind::Module),
    ];

    /// The kind a title announces, with the title after the announcing words.
    pub(crate) fn split(title: &str) -> Option<(PageKind, &str)> {
        Self::WORDS
            .iter()
            .find_map(|(word, kind)| title.strip_prefix(*word).map(|rest| (*kind, rest)))
    }
}
