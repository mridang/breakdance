//! The relation notes a member's aside prints: what it inherits, overrides or implements.

/// The relation a note names; each one is stored on the symbol under its own key.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Relation {
    InheritedFrom,
    Overwrites,
    ImplementationOf,
}

impl Relation {
    /// The prefixes TypeDoc prints before a label, with the relation each one means.
    const PREFIXES: [(&'static str, Relation); 3] = [
        ("Inherited from ", Relation::InheritedFrom),
        ("Overrides ", Relation::Overwrites),
        ("Implementation of ", Relation::ImplementationOf),
    ];

    /// The `ext` key the relation's label is stored under.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::InheritedFrom => "inherited_from",
            Self::Overwrites => "overwrites",
            Self::ImplementationOf => "implementation_of",
        }
    }
}

/// One relation note as read: the relation and the label it names.
#[derive(Clone)]
pub(crate) struct RelationNote {
    pub(crate) relation: Relation,
    pub(crate) label: String,
}

impl RelationNote {
    /// The note a paragraph states, when it starts with one of the relation prefixes.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        Relation::PREFIXES.iter().find_map(|(prefix, relation)| {
            text.strip_prefix(prefix).map(|rest| Self {
                relation: *relation,
                label: rest.trim_end_matches('.').to_string(),
            })
        })
    }
}
