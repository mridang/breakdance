//! The typed page model the Rust readers fill: the symbol a page yields with its Rust extras, the
//! members and notes found beneath it, and the item kinds and receivers the reader handles.

use crate::base::html::Entry;
use crate::model::{Kind, Symbol, Unresolved};

/// The item kinds the reader handles, by the body-class word rustdoc gives each item page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ItemKind {
    /// A `struct` page.
    Struct,
    /// An `enum` page.
    Enum,
    /// A `union` page.
    Union,
    /// A `trait` page.
    Trait,
    /// A `traitalias` page, which is read as a trait.
    TraitAlias,
    /// A `fn` page.
    Function,
    /// A `type` page: a type alias.
    Type,
    /// A `constant` page.
    Constant,
    /// A `static` page.
    Static,
    /// A `macro`, `derive` or `attr` page.
    Macro,
}

impl ItemKind {
    /// The item kind a body-class word names; none for pages the reader does not handle.
    pub(crate) fn of(word: &str) -> Option<Self> {
        Some(match word {
            "struct" => Self::Struct,
            "enum" => Self::Enum,
            "union" => Self::Union,
            "trait" => Self::Trait,
            "traitalias" => Self::TraitAlias,
            "fn" => Self::Function,
            "type" => Self::Type,
            "constant" => Self::Constant,
            "static" => Self::Static,
            "macro" | "derive" | "attr" => Self::Macro,
            _ => return None,
        })
    }

    /// The keyword a declaration spells before the name (a trait alias is declared as a trait).
    pub(crate) fn keyword(self) -> &'static str {
        match self {
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Union => "union",
            Self::Trait | Self::TraitAlias => "trait",
            Self::Type => "type",
            Self::Function => "fn",
            Self::Constant => "const",
            Self::Static => "static",
            Self::Macro => "macro",
        }
    }

    /// The symbol kind the item becomes.
    pub(crate) fn kind(self) -> Kind {
        match self {
            Self::Struct => Kind::Struct,
            Self::Enum => Kind::Enum,
            Self::Union => Kind::Union,
            Self::Trait | Self::TraitAlias => Kind::Trait,
            Self::Type => Kind::TypeAlias,
            Self::Constant => Kind::Constant,
            Self::Static => Kind::Variable,
            Self::Function => Kind::Function,
            Self::Macro => Kind::Macro,
        }
    }
}

/// What rustdoc elides from a declaration: fields, variants and the tuple positions shown as `_`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stripped {
    /// Some fields are not shown (`private fields` or `fields omitted`).
    pub(crate) fields: bool,
    /// Some variants are not shown (`variants omitted`).
    pub(crate) variants: bool,
    /// Tuple positions rendered as `_`.
    pub(crate) positions: Vec<usize>,
}

impl Stripped {
    /// The elisions a declaration's text announces: `private fields`, `fields omitted` or
    /// `variants omitted`.
    pub(crate) fn of_declaration(raw: &str) -> Self {
        Self {
            fields: raw.contains("private fields") || raw.contains("fields omitted"),
            variants: raw.contains("variants omitted"),
            positions: vec![],
        }
    }
}

/// The spelling of a method's receiver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Receiver {
    /// `self`.
    Value,
    /// `&self`.
    Ref,
    /// A receiver taken by mutable reference.
    RefMut,
    /// `self: T`.
    Typed,
}

impl Receiver {
    /// The word the extras carry for this receiver.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Value => "value",
            Self::Ref => "ref",
            Self::RefMut => "ref_mut",
            Self::Typed => "typed",
        }
    }
}

/// A method's receiver as written: its kind and the parameter's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelfParam {
    /// The receiver's spelling.
    pub(crate) kind: Receiver,
    /// The parameter as written.
    pub(crate) text: String,
}

/// The impl block a member was declared in, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImplScope {
    /// The type the block is for (`Trait for Type`, or the type alone).
    pub(crate) ty: String,
    /// The block's generic parameters, as written between its angle brackets.
    pub(crate) generics: String,
    /// The block's where-clause, normalised.
    pub(crate) wheres: String,
}

/// One trait implementation listed on a type's page, with the members it provides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TraitImpl {
    /// The trait as written.
    pub(crate) trait_text: String,
    /// The block's generic parameters, as written.
    pub(crate) generics: String,
    /// The block's where-clause, normalised.
    pub(crate) wheres: String,
    /// The names of the items the implementation defines.
    pub(crate) items: Vec<String>,
}

/// Rust-specific facts with no slot in the shared model. `ext` in `ext.rs` turns them into the
/// symbol's extras; a field left at its default adds nothing.
#[derive(Default)]
pub(crate) struct Extras {
    /// The cfg portability note the page shows.
    pub(crate) portability: Option<String>,
    /// The elisions the declaration announces.
    pub(crate) stripped: Stripped,
    /// The receiver of a method.
    pub(crate) self_param: Option<SelfParam>,
    /// The impl block a member belongs to.
    pub(crate) impl_scope: Option<ImplScope>,
    /// The trait implementations an item's page lists.
    pub(crate) trait_impls: Vec<TraitImpl>,
    /// The auto traits the item implements.
    pub(crate) auto_traits: Vec<String>,
    /// The blanket impls the item's page lists.
    pub(crate) blanket_impls: Vec<String>,
    /// Const parameter names with their types, in declaration order.
    pub(crate) const_params: Vec<(String, String)>,
    /// Where-clause predicates that no declared parameter takes.
    pub(crate) where_rest: Vec<String>,
    /// Associated type bounds; present (even empty) once the declaration has a `:`.
    pub(crate) assoc_bounds: Option<Vec<String>>,
    /// The shape of a struct: `plain`, `tuple` or `unit`.
    pub(crate) struct_kind: Option<&'static str>,
    /// Whether a trait is dyn compatible, when the page says.
    pub(crate) dyn_compatible: Option<bool>,
    /// The crate version, set on the crate root only.
    pub(crate) crate_version: Option<String>,
    /// Set on the crate root only: the list of what the HTML cannot give.
    pub(crate) html_gaps: bool,
    /// Whether a module page is the crate root or a module.
    pub(crate) rust_kind: Option<&'static str>,
    /// The item a re-export names, for a re-export of another crate's item.
    pub(crate) reexport_of: Option<String>,
    /// The other public paths this item is re-exported as.
    pub(crate) reexported_as: Vec<String>,
}

/// One symbol with its Rust extras still typed.
pub(crate) struct Draft {
    /// The symbol the draft stands for.
    pub(crate) symbol: Symbol,
    /// The Rust-only facts of the symbol.
    pub(crate) extras: Extras,
}

impl Draft {
    /// A draft of the symbol with no extras yet.
    pub(crate) fn new(symbol: Symbol) -> Self {
        Self {
            symbol,
            extras: Extras::default(),
        }
    }
}

/// The members, gaps and re-exports found beneath a page's own object.
#[derive(Default)]
pub(crate) struct Found {
    /// The member drafts, in document order.
    pub(crate) members: Vec<Draft>,
    /// What the page's readers could not read.
    pub(crate) gaps: Vec<Unresolved>,
    /// (documented target id, public path it is re-exported as).
    pub(crate) reexports: Vec<(String, String)>,
}

impl Found {
    /// A found set holding the given members, in order.
    pub(crate) fn of_members(drafts: Vec<Draft>) -> Self {
        Self {
            members: drafts,
            ..Self::default()
        }
    }

    /// A found set holding one member.
    pub(crate) fn member(draft: Draft) -> Self {
        Self::of_members(vec![draft])
    }

    /// A found set holding one gap.
    pub(crate) fn gap(symbol: &str, reason: &str) -> Self {
        Self {
            gaps: vec![Unresolved {
                symbol: Some(symbol.to_string()),
                reason: reason.to_string(),
            }],
            ..Self::default()
        }
    }

    /// A found set holding one re-export: the documented target and the path it is exported as.
    pub(crate) fn reexport(target: String, export: String) -> Self {
        Self {
            reexports: vec![(target, export)],
            ..Self::default()
        }
    }

    /// The found sets joined in order, each part's members, gaps and re-exports after the last.
    pub(crate) fn concat(parts: Vec<Found>) -> Self {
        let (members, rest): (
            Vec<Vec<Draft>>,
            Vec<(Vec<Unresolved>, Vec<(String, String)>)>,
        ) = parts
            .into_iter()
            .map(|p| (p.members, (p.gaps, p.reexports)))
            .unzip();
        let (gaps, reexports): (Vec<Vec<Unresolved>>, Vec<Vec<(String, String)>>) =
            rest.into_iter().unzip();
        Self {
            members: members.into_iter().flatten().collect(),
            gaps: gaps.into_iter().flatten().collect(),
            reexports: reexports.into_iter().flatten().collect(),
        }
    }
}

/// A page read in full: its own object and what was found beneath it.
pub(crate) struct Reading {
    /// The page's own object.
    pub(crate) own: Draft,
    /// The members, gaps and re-exports beneath it.
    pub(crate) found: Found,
}

impl Reading {
    /// The page's entry: the own object as its signature, the members beneath it, and the notes.
    pub(crate) fn into_entry(
        self,
        kind: &'static str,
        version: Option<String>,
        crate_root: bool,
    ) -> Entry<RustSig> {
        let Found {
            members,
            gaps,
            reexports,
        } = self.found;
        let top = RustSig::entry(kind, self.own);
        Entry {
            sig: RustSig {
                draft: top.sig.draft,
                notes: Notes {
                    gaps,
                    reexports,
                    version,
                    crate_root,
                },
            },
            members: members
                .into_iter()
                .map(|d| RustSig::entry("member", d))
                .collect(),
            ..top
        }
    }
}

/// What a page says about itself, kept on the page's entry only.
#[derive(Default)]
pub(crate) struct Notes {
    /// Gaps found while reading the page.
    pub(crate) gaps: Vec<Unresolved>,
    /// (documented target id, public path it is re-exported as).
    pub(crate) reexports: Vec<(String, String)>,
    /// The rustdoc version of the page's `rustdoc-vars` meta tag.
    pub(crate) version: Option<String>,
    /// Whether the page is the crate root.
    pub(crate) crate_root: bool,
}

/// The typed signature of one rustdoc entry: the draft its page yields, and the page's notes.
#[derive(Default)]
pub(crate) struct RustSig {
    /// The symbol the entry stands for, when its page yields one.
    pub(crate) draft: Option<Draft>,
    /// What the page says about itself.
    pub(crate) notes: Notes,
}

impl RustSig {
    /// An entry with no members whose signature is the given draft.
    pub(crate) fn entry(kind: &'static str, draft: Draft) -> Entry<RustSig> {
        let name = draft.symbol.name.clone();
        let docs = draft.symbol.docs.clone();
        let base = Entry::new(
            kind,
            draft.symbol.id.clone(),
            draft.symbol.modifiers.clone(),
            RustSig::default(),
        );
        Entry {
            name,
            docs,
            sig: RustSig {
                draft: Some(draft),
                notes: Notes::default(),
            },
            ..base
        }
    }
}
