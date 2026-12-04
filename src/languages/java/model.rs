//! The typed values the Java adapter reads from javadoc pages: a declared type, its members, their
//! parameters and type parameters, and the kinds and modifiers javadoc prints.

/// A class, interface, enum, record or annotation type, as its javadoc class page declares it.
#[derive(Debug, Default)]
pub(crate) struct Type {
    /// What kind of type the page declares.
    pub(crate) kind: TypeKind,
    /// The package-qualified name, with enclosing types: `demo.Outer.Inner`.
    pub(crate) qualified_name: String,
    /// Whether the type is declared inside another type.
    pub(crate) nesting: Nesting,
    /// The modifiers, printed and implicit, in javadoc's order.
    pub(crate) modifiers: Vec<Modifier>,
    /// The annotations the signature prints, with their arguments.
    pub(crate) annotations: Vec<String>,
    /// Whether the page marks the type deprecated.
    pub(crate) deprecated: bool,
    /// The docs as the raw comment would read: description, `@deprecated` and tag lines.
    pub(crate) doc: Option<String>,
    /// The type parameters the type declares.
    pub(crate) type_parameters: Vec<TypeParameter>,
    /// The superclass, implicit ones (`java.lang.Object`, ...) included.
    pub(crate) superclass: Option<String>,
    /// The implemented interfaces, or the extended ones for an interface.
    pub(crate) interfaces: Vec<String>,
    /// The subtypes a sealed type permits.
    pub(crate) permits: Vec<String>,
    /// The members, record components first, then the detail sections in page order.
    pub(crate) members: Vec<Member>,
}

/// A method, constructor, field, enum constant or record component of a type.
#[derive(Debug, Default)]
pub(crate) struct Member {
    /// What kind of member it is.
    pub(crate) kind: MemberKind,
    /// The name; `<init>` for a constructor.
    pub(crate) name: String,
    /// The modifiers, printed and implicit, in javadoc's order.
    pub(crate) modifiers: Vec<Modifier>,
    /// The annotations the signature prints, with their arguments.
    pub(crate) annotations: Vec<String>,
    /// Whether the page marks the member deprecated.
    pub(crate) deprecated: bool,
    /// The docs as the raw comment would read: description, `@deprecated` and tag lines.
    pub(crate) doc: Option<String>,
    /// The type parameters a generic method declares.
    pub(crate) type_parameters: Vec<TypeParameter>,
    /// A method's result type; `void` for a constructor.
    pub(crate) return_type: Option<String>,
    /// Whether the last parameter is variadic.
    pub(crate) var_args: bool,
    /// An annotation element's `Default:` value.
    pub(crate) default_value: Option<String>,
    /// The parameters, in order.
    pub(crate) parameters: Vec<Parameter>,
    /// The exception types after `throws`.
    pub(crate) throws: Vec<String>,
    /// The declared type of a field, enum constant or record component.
    pub(crate) ty: Option<String>,
    /// A constant field's value, from `constant-values.html`.
    pub(crate) constant_value: Option<String>,
}

/// One parameter of a method or constructor, or one record component before it becomes a member.
#[derive(Debug, Default)]
pub(crate) struct Parameter {
    /// The parameter name.
    pub(crate) name: String,
    /// The declared type; a variadic `T...` reads as `T[]`.
    pub(crate) ty: String,
    /// The annotations the signature prints on the parameter.
    pub(crate) annotations: Vec<String>,
}

/// A type parameter, such as `T extends Comparable<T> & Serializable`.
#[derive(Debug, Default)]
pub(crate) struct TypeParameter {
    /// The type variable's name.
    pub(crate) name: String,
    /// The bounds after `extends`, in order.
    pub(crate) bounds: Vec<String>,
}

/// The kind of a declared type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TypeKind {
    /// A class.
    #[default]
    Class,
    /// An interface.
    Interface,
    /// An enum.
    Enum,
    /// A record.
    Record,
    /// An annotation type (`@interface`).
    AnnotationType,
}

impl TypeKind {
    /// The kind name the snapshot's `ext` carries.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Class => "CLASS",
            Self::Interface => "INTERFACE",
            Self::Enum => "ENUM",
            Self::Record => "RECORD",
            Self::AnnotationType => "ANNOTATION_TYPE",
        }
    }

    /// The kind a class page heading's title names, such as `Interface Shapes`.
    pub(crate) fn from_title(title: &str) -> Self {
        [
            ("Annotation", Self::AnnotationType),
            ("Enum", Self::Enum),
            ("Record", Self::Record),
            ("Interface", Self::Interface),
        ]
        .into_iter()
        .find(|(prefix, _)| title.starts_with(prefix))
        .map_or(Self::Class, |(_, kind)| kind)
    }

    /// Whether the type is an interface or an annotation type, whose members are abstract.
    pub(crate) fn is_interface(self) -> bool {
        matches!(self, Self::Interface | Self::AnnotationType)
    }
}

/// The kind of a member.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum MemberKind {
    /// A method, or an annotation type's element.
    #[default]
    Method,
    /// A constructor.
    Constructor,
    /// A field.
    Field,
    /// An enum constant.
    EnumConstant,
    /// A record component.
    RecordComponent,
}

impl MemberKind {
    /// The kind name the snapshot's `ext` carries.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Method => "METHOD",
            Self::Constructor => "CONSTRUCTOR",
            Self::Field => "FIELD",
            Self::EnumConstant => "ENUM_CONSTANT",
            Self::RecordComponent => "RECORD_COMPONENT",
        }
    }
}

/// Whether a type sits at the top level of its package or inside another type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Nesting {
    /// Declared directly in its package.
    #[default]
    TopLevel,
    /// Declared inside another type.
    Member,
}

impl Nesting {
    /// The nesting name the snapshot's `ext` carries.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::TopLevel => "TOP_LEVEL",
            Self::Member => "MEMBER",
        }
    }
}

/// A modifier word a declaration prints. Words Java does not define are kept as `Other`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Modifier {
    /// `public`.
    Public,
    /// `protected`.
    Protected,
    /// `private`.
    Private,
    /// `abstract`.
    Abstract,
    /// `default`, on an interface method.
    Default,
    /// `static`.
    Static,
    /// `sealed`.
    Sealed,
    /// `non-sealed`.
    NonSealed,
    /// `final`.
    Final,
    /// `transient`.
    Transient,
    /// `volatile`.
    Volatile,
    /// `synchronized`.
    Synchronized,
    /// `native`.
    Native,
    /// `strictfp`.
    Strictfp,
    /// Any other word, kept as printed.
    Other(String),
}

impl Modifier {
    /// The modifiers Java defines, in the order javadoc prints them.
    const ORDER: [Modifier; 14] = [
        Self::Public,
        Self::Protected,
        Self::Private,
        Self::Abstract,
        Self::Default,
        Self::Static,
        Self::Sealed,
        Self::NonSealed,
        Self::Final,
        Self::Transient,
        Self::Volatile,
        Self::Synchronized,
        Self::Native,
        Self::Strictfp,
    ];

    /// Reads one modifier word as javadoc prints it.
    pub(crate) fn from_word(word: &str) -> Self {
        Self::ORDER
            .into_iter()
            .find(|m| m.word() == word)
            .unwrap_or_else(|| Self::Other(word.to_string()))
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

    /// The position in javadoc's printed order; words Java does not define come last.
    pub(crate) fn rank(&self) -> usize {
        Self::ORDER
            .iter()
            .position(|m| m == self)
            .unwrap_or(usize::MAX)
    }

    /// Whether the modifier is a visibility word.
    pub(crate) fn is_visibility(&self) -> bool {
        matches!(self, Self::Public | Self::Protected | Self::Private)
    }
}

#[cfg(test)]
#[path = "model.test.rs"]
mod tests;
