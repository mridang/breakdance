//! Typed input of the PHP adapter: the classes, their members and the namespace functions that the
//! phpDocumentor HTML readers return. [`crate::php::parser::adapt`] converts them into symbols.
//! Only what those pages show is held here, so a field the pages never give does not exist.

/// The class-like entries and the namespace-level functions read from one set of pages.
pub(crate) struct Input {
    pub(crate) classes: Vec<Class>,
    pub(crate) functions: Vec<Method>,
}

/// The kind word of a class-like entry, as the page's article token gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClassKind {
    Class,
    Interface,
    Trait,
    Enum,
}

impl ClassKind {
    /// The kind word, as it is kept in `ext["kind"]`.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ClassKind::Class => "class",
            ClassKind::Interface => "interface",
            ClassKind::Trait => "trait",
            ClassKind::Enum => "enum",
        }
    }
}

/// One class-like entry: a class, interface, trait or enum.
pub(crate) struct Class {
    pub(crate) name: String,
    pub(crate) kind: ClassKind,
    pub(crate) is_abstract: bool,
    pub(crate) is_final: bool,
    pub(crate) file: Option<String>,
    pub(crate) doc_comment: Option<String>,
    pub(crate) constants: Vec<Const>,
    pub(crate) properties: Vec<Prop>,
    pub(crate) methods: Vec<Method>,
}

/// One class constant with its native type, when the page shows one.
pub(crate) struct Const {
    pub(crate) name: String,
    pub(crate) visibility: String,
    pub(crate) is_final: bool,
    pub(crate) ty: Option<Ty>,
    pub(crate) value: Literal,
    pub(crate) doc_comment: Option<String>,
    pub(crate) deprecated: bool,
}

/// One property. The page does not give a native type for a property, so none is held.
pub(crate) struct Prop {
    pub(crate) name: String,
    pub(crate) visibility: String,
    pub(crate) is_static: bool,
    pub(crate) readonly: bool,
    pub(crate) has_default: bool,
    pub(crate) default: Literal,
    pub(crate) doc_comment: Option<String>,
    pub(crate) deprecated: bool,
}

/// One method, or one namespace-level function (which has no visibility, so it is empty).
pub(crate) struct Method {
    pub(crate) name: String,
    pub(crate) visibility: String,
    pub(crate) is_static: bool,
    pub(crate) is_abstract: bool,
    pub(crate) is_final: bool,
    pub(crate) return_type: Option<Ty>,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) doc_comment: Option<String>,
    pub(crate) deprecated: bool,
    pub(crate) line: Option<u64>,
}

/// One parameter of a method or function. `default` is the default as PHP source text.
pub(crate) struct Parameter {
    pub(crate) name: String,
    pub(crate) position: Option<u64>,
    pub(crate) ty: Option<Ty>,
    pub(crate) optional: bool,
    pub(crate) variadic: bool,
    pub(crate) by_ref: bool,
    pub(crate) default: Option<String>,
}

/// A native type as the page shows it, with its nullable flag.
pub(crate) struct Ty {
    pub(crate) text: String,
    pub(crate) nullable: bool,
}

/// A literal value of a default or a constant, read from the page's source text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Literal {
    Null,
    Bool(bool),
    Int(i64),
    /// Always finite: the page's non-finite spellings are read as `Null`.
    Float(f64),
    Str(String),
}
