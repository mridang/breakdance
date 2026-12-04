//! The typed model of one `dart doc` package: the entries the page readers produce, filed into the
//! sections of the package, and the member sources the member pages declare. The snapshot builder
//! reads this model; nothing in it is untyped.

use std::collections::BTreeMap;
use std::iter::once;

/// The annotations and `factory` flag each member's own page declares, keyed by (owner, name).
/// The first page of a member wins.
pub(crate) type MemberSources = BTreeMap<(String, String), (Vec<String>, bool)>;

/// One entry the readers produce: a declaration with its members, a member, or a library member.
/// Its labels are the badges its page shows beside its name.
#[derive(Clone)]
pub(crate) struct Entry {
    /// The name the entry is known by.
    pub(crate) name: String,
    /// The badges the page shows: modifiers for a declaration, annotations for a member.
    pub(crate) labels: Vec<String>,
    /// The docstring, one `///` line per line of the description, when the page has one.
    pub(crate) docs: Option<String>,
    /// The typed signature.
    pub(crate) sig: Sig,
    /// The members of a declaration, in the order its summary lists them.
    pub(crate) members: Vec<Entry>,
}

impl Entry {
    /// The entry with its signature replaced by `f` applied to the current one.
    pub(crate) fn map_sig(self, f: impl FnOnce(Sig) -> Sig) -> Self {
        Entry {
            sig: f(self.sig),
            ..self
        }
    }
}

/// The kind of an entry. A declaration is filed under its section; a member under the list of its
/// kind. `Member` is a member page, which only declares the source of a member.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A class.
    Class,
    /// A mixin.
    Mixin,
    /// An enum.
    Enum,
    /// An extension.
    Extension,
    /// An extension type.
    ExtensionType,
    /// A typedef.
    Typedef,
    /// A constructor.
    Constructor,
    /// A method.
    Method,
    /// A getter.
    Getter,
    /// A setter.
    Setter,
    /// A field.
    Field,
    /// An enum constant.
    EnumConstant,
    /// A top-level function.
    Function,
    /// A top-level variable.
    Variable,
    /// A member page, which declares the source of a member.
    #[default]
    Member,
}

impl Kind {
    /// The name the shared entry reports for the kind, and the kind a declaration is dumped as.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Class => "class",
            Self::Mixin => "mixin",
            Self::Enum => "enum",
            Self::Extension => "extension",
            Self::ExtensionType => "extension-type",
            Self::Typedef => "typedef",
            Self::Constructor => "constructor",
            Self::Method => "method",
            Self::Getter => "getter",
            Self::Setter => "setter",
            Self::Field => "field",
            Self::EnumConstant => "constant",
            Self::Function => "function",
            Self::Variable => "variable",
            Self::Member => "member",
        }
    }

    /// The declaration kind a heading names, or `None` for any other word.
    pub(crate) fn declaration(word: &str) -> Option<Self> {
        Some(match word {
            "class" => Self::Class,
            "mixin" => Self::Mixin,
            "enum" => Self::Enum,
            "extension" => Self::Extension,
            "extension-type" => Self::ExtensionType,
            "typedef" => Self::Typedef,
            _ => return None,
        })
    }

    /// An entry of this kind named `name`, with an empty signature.
    pub(crate) fn entry(self, name: &str) -> Entry {
        Entry {
            name: name.to_string(),
            labels: vec![],
            docs: None,
            sig: Sig::of(self),
            members: vec![],
        }
    }
}

/// The kind of constructor: one that builds its own instance, or a factory that returns another.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ctor {
    /// A generative constructor.
    Generative,
    /// A factory constructor.
    Factory,
}

/// The badges of a member that its page shows beside its name.
#[derive(Default, Clone, Copy)]
pub(crate) struct Flags {
    /// Whether the member is static.
    pub(crate) is_static: bool,
    /// Whether the member is abstract.
    pub(crate) is_abstract: bool,
    /// Whether the member is const.
    pub(crate) is_const: bool,
    /// Whether the member is final.
    pub(crate) is_final: bool,
    /// Whether the member is late.
    pub(crate) is_late: bool,
}

/// How a parameter is passed: positional or named, and whether it is required.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParamKind {
    /// A required positional parameter.
    RequiredPositional,
    /// An optional positional parameter.
    OptionalPositional,
    /// A required named parameter.
    RequiredNamed,
    /// An optional named parameter.
    OptionalNamed,
}

impl ParamKind {
    /// The name the parameter kind is written under.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::RequiredPositional => "requiredPositional",
            Self::OptionalPositional => "optionalPositional",
            Self::RequiredNamed => "requiredNamed",
            Self::OptionalNamed => "optionalNamed",
        }
    }
}

/// One parameter of a callable, as its signature shows it.
#[derive(Clone)]
pub(crate) struct Param {
    /// The name of the parameter.
    pub(crate) name: String,
    /// How the parameter is passed.
    pub(crate) kind: ParamKind,
    /// The type of the parameter, when the page shows one.
    pub(crate) ty: Option<String>,
    /// The default value, when the page shows one.
    pub(crate) default: Option<String>,
}

/// A type parameter of a declaration or a member, with its bound when it has one.
#[derive(Clone)]
pub(crate) struct TypeParam {
    /// The name of the type parameter.
    pub(crate) name: String,
    /// The bound the type parameter extends, when it has one.
    pub(crate) bound: Option<String>,
}

/// The superclass, implemented types, mixins and `on` constraints of a declaration.
#[derive(Default, Clone)]
pub(crate) struct Supertypes {
    /// The superclass, when the declaration has one.
    pub(crate) extends: Option<String>,
    /// The types the declaration implements.
    pub(crate) implements: Vec<String>,
    /// The mixins the declaration mixes in.
    pub(crate) mixins: Vec<String>,
    /// The superclass constraints of a mixin.
    pub(crate) on: Vec<String>,
}

/// A library-private type the public API names: not documented, so it is only a stub.
#[derive(Clone)]
pub(crate) struct Stub {
    /// The name of the type.
    pub(crate) name: String,
    /// The id prefix of the library that declares it.
    pub(crate) declared_in: String,
}

/// The source a member page declares for a member of `owner`.
#[derive(Clone)]
pub(crate) struct DeclSource {
    /// The class, mixin, enum or extension the member belongs to, or the library.
    pub(crate) owner: String,
    /// The annotations written before the declaration, without the `@`.
    pub(crate) annotations: Vec<String>,
    /// Whether the declaration is a `factory`.
    pub(crate) factory: bool,
}

/// The typed signature of an entry. Declarations fill `supers`; callables fill `params` and
/// `returns`; fields fill `ty` and `init`. `declared_in` is the id prefix of the library that
/// declares a library-level entry.
#[derive(Default, Clone)]
pub(crate) struct Sig {
    /// The kind of the entry.
    pub(crate) kind: Kind,
    /// The id prefix of the library that declares the entry.
    pub(crate) declared_in: Option<String>,
    /// The source a member page declares, until the entry is filed.
    pub(crate) source: Option<DeclSource>,
    /// Whether the entry is deprecated.
    pub(crate) deprecated: bool,
    /// The badges of the entry.
    pub(crate) flags: Flags,
    /// The type parameters of the entry.
    pub(crate) type_params: Vec<TypeParam>,
    /// The parameters of a callable, when it has a list.
    pub(crate) params: Option<Vec<Param>>,
    /// The return type of a callable.
    pub(crate) returns: Option<String>,
    /// The kind of a constructor.
    pub(crate) ctor: Option<Ctor>,
    /// The type of a field, constant or property.
    pub(crate) ty: Option<String>,
    /// The initializer of a field or constant.
    pub(crate) init: Option<String>,
    /// The type a typedef aliases.
    pub(crate) aliased: Option<String>,
    /// The supertypes of a declaration.
    pub(crate) supers: Supertypes,
}

impl Sig {
    /// An empty signature of the given kind.
    pub(crate) fn of(kind: Kind) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }
}

/// One package: the entries of its entry library, filed by section. `referenced` maps each type
/// name the pages name to the libraries that declare it.
pub(crate) struct Package {
    /// The name of the package.
    pub(crate) name: String,
    /// The entry file of the entry library.
    pub(crate) entry_file: String,
    /// The classes of the entry library.
    pub(crate) classes: Vec<Entry>,
    /// The mixins of the entry library.
    pub(crate) mixins: Vec<Entry>,
    /// The enums of the entry library.
    pub(crate) enums: Vec<Entry>,
    /// The extensions of the entry library.
    pub(crate) extensions: Vec<Entry>,
    /// The extension types of the entry library.
    pub(crate) extension_types: Vec<Entry>,
    /// The typedefs of the entry library.
    pub(crate) typedefs: Vec<Entry>,
    /// The stubs of library-private names the public API names.
    pub(crate) hidden: Vec<Stub>,
    /// The top-level functions of the entry library.
    pub(crate) functions: Vec<Entry>,
    /// The top-level getters of the entry library.
    pub(crate) getters: Vec<Entry>,
    /// The top-level setters of the entry library.
    pub(crate) setters: Vec<Entry>,
    /// The top-level variables of the entry library.
    pub(crate) variables: Vec<Entry>,
    /// The libraries each referenced type name is declared in.
    pub(crate) referenced: BTreeMap<String, Vec<String>>,
}

/// The id prefix of the entry library's declarations: `package:<name>/<entry file>`.
pub(crate) fn prefix_of(name: &str, entry_file: &str) -> String {
    format!("package:{name}/{entry_file}")
}

/// The entries of one kind, in the order given.
fn of_kind(entries: &[Entry], kind: Kind) -> Vec<Entry> {
    entries
        .iter()
        .filter(|e| e.sig.kind == kind)
        .cloned()
        .collect()
}

/// Whether a member of a declaration is one the member pages can declare a source for.
fn is_member(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Constructor | Kind::Method | Kind::Getter | Kind::Setter | Kind::Field
    )
}

/// Adds the annotations a member page declares for `m`, and makes a constructor a factory when its
/// page says so. An annotation the member already has is not added again.
fn apply(m: Entry, sources: &MemberSources, owner: &str, ctor: bool) -> Entry {
    match sources.get(&(owner.to_string(), m.name.clone())) {
        None => m,
        Some((annotations, factory)) => {
            let labels = annotations.iter().fold(m.labels, |acc, ann| {
                if acc.contains(ann) {
                    acc
                } else {
                    acc.into_iter().chain(once(ann.clone())).collect()
                }
            });
            let sig = if ctor && *factory {
                Sig {
                    ctor: Some(Ctor::Factory),
                    ..m.sig
                }
            } else {
                m.sig
            };
            Entry { labels, sig, ..m }
        }
    }
}

/// A class-like declaration with its members attached to their member sources.
fn attach_decl(decl: Entry, sources: &MemberSources) -> Entry {
    let owner = decl.name.clone();
    let members = decl
        .members
        .into_iter()
        .map(|m| {
            if is_member(m.sig.kind) {
                let ctor = m.sig.kind == Kind::Constructor;
                apply(m, sources, &owner, ctor)
            } else {
                m
            }
        })
        .collect();
    Entry { members, ..decl }
}

impl Package {
    /// The package from the entries the readers produce, filed by their kind. An entry of a kind
    /// with no section is not filed. The stubs and the referenced names are set by the reader.
    pub(crate) fn filed(name: &str, entry_file: &str, entries: &[Entry]) -> Self {
        Self {
            name: name.to_string(),
            entry_file: entry_file.to_string(),
            classes: of_kind(entries, Kind::Class),
            mixins: of_kind(entries, Kind::Mixin),
            enums: of_kind(entries, Kind::Enum),
            extensions: of_kind(entries, Kind::Extension),
            extension_types: of_kind(entries, Kind::ExtensionType),
            typedefs: of_kind(entries, Kind::Typedef),
            hidden: vec![],
            functions: of_kind(entries, Kind::Function),
            getters: of_kind(entries, Kind::Getter),
            setters: of_kind(entries, Kind::Setter),
            variables: of_kind(entries, Kind::Variable),
            referenced: BTreeMap::new(),
        }
    }

    /// The package with each member that a member page declares given that page's annotations and
    /// `factory` flag. Class members are looked up by their class, the top-level members of the
    /// entry library `lib` by the library.
    pub(crate) fn attached(self, sources: &MemberSources, lib: &str) -> Self {
        Self {
            classes: self
                .classes
                .into_iter()
                .map(|d| attach_decl(d, sources))
                .collect(),
            mixins: self
                .mixins
                .into_iter()
                .map(|d| attach_decl(d, sources))
                .collect(),
            enums: self
                .enums
                .into_iter()
                .map(|d| attach_decl(d, sources))
                .collect(),
            extensions: self
                .extensions
                .into_iter()
                .map(|d| attach_decl(d, sources))
                .collect(),
            extension_types: self
                .extension_types
                .into_iter()
                .map(|d| attach_decl(d, sources))
                .collect(),
            functions: self
                .functions
                .into_iter()
                .map(|m| apply(m, sources, lib, false))
                .collect(),
            getters: self
                .getters
                .into_iter()
                .map(|m| apply(m, sources, lib, false))
                .collect(),
            setters: self
                .setters
                .into_iter()
                .map(|m| apply(m, sources, lib, false))
                .collect(),
            variables: self
                .variables
                .into_iter()
                .map(|m| apply(m, sources, lib, false))
                .collect(),
            ..self
        }
    }

    /// The id prefix of the entry library's declarations: `package:<name>/<entry file>`.
    pub(crate) fn prefix(&self) -> String {
        prefix_of(&self.name, &self.entry_file)
    }
}

#[cfg(test)]
#[path = "model.test.rs"]
mod tests;
