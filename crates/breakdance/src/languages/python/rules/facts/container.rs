//! The old-side containers whose implementers a new member breaks: a Protocol, an ABC, or a TypedDict.

use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::SymbolKind;

/// A container kind whose implementers a new member can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Container {
    /// Every member of a Protocol is required of its structural implementers.
    Protocol,
    /// Only an abstract member of an ABC is required of its subclasses.
    AbstractBase,
    /// Every key of a total TypedDict that is not `NotRequired` is required of the callers that
    /// build one.
    TypedDict {
        /// Whether the class is declared `total=False`, which makes every key optional.
        total: bool,
    },
}

impl Container {
    /// The container kind of an old-side symbol, or `None` when adding members breaks nothing.
    pub(crate) fn of(owner: &Symbol) -> Option<Container> {
        let bases = owner.shape().related("extends");
        if owner.is_kind(SymbolKind::Protocol) {
            Some(Container::Protocol)
        } else if owner.is_kind(SymbolKind::Class)
            && bases.iter().any(|text| matches!(*text, "ABC" | "abc.ABC"))
        {
            Some(Container::AbstractBase)
        } else if (owner.is_kind(SymbolKind::Class) || owner.is_kind(SymbolKind::Struct))
            && bases.iter().any(|text| {
                matches!(
                    *text,
                    "TypedDict" | "typing.TypedDict" | "typing_extensions.TypedDict"
                )
            })
        {
            let total = owner.shape().attribute("ext.typeddict.not_total") != Some("true")
                && !bases
                    .iter()
                    .any(|text| text.replace(' ', "").contains("total=False"));
            Some(Container::TypedDict { total })
        } else {
            None
        }
    }

    /// Whether adding the member to this container breaks its implementers. Every member of a
    /// Protocol does; only an abstract member of an ABC does.
    pub(crate) fn requires(self, member: &Symbol) -> bool {
        match self {
            Container::Protocol => true,
            Container::AbstractBase => member.has_modifier("abstract"),
            Container::TypedDict { total } => {
                total
                    && member.type_text().is_some_and(|text| {
                        !(text.starts_with("NotRequired[")
                            || text.starts_with("typing.NotRequired[")
                            || text.starts_with("typing_extensions.NotRequired["))
                    })
            }
        }
    }

    /// The detail a finding names for a container with this qualified name.
    pub(crate) fn detail(self, name: &str) -> String {
        match self {
            Container::Protocol => format!("protocol {name}"),
            Container::AbstractBase => format!("abstract base class {name}"),
            Container::TypedDict { .. } => format!("typed dictionary {name}"),
        }
    }
}
