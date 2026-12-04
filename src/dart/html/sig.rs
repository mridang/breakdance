//! The typed signature of a Dart entry: what the shared entry fields do not hold.

/// Where a declaration or library member was read, and the name it is exported under.
#[derive(Clone)]
pub(super) struct Declared {
    pub(super) declared_in: String,
    pub(super) exported_as: Option<String>,
}

/// What a member page says about its source: its owner, leading annotations and `factory` flag.
pub(super) struct Source {
    pub(super) owner: String,
    pub(super) annotations: Vec<String>,
    pub(super) factory: bool,
}

/// How a parameter is passed.
#[derive(Clone, Copy)]
pub(super) enum ParamKind {
    RequiredPositional,
    OptionalPositional,
    RequiredNamed,
    OptionalNamed,
}

impl ParamKind {
    /// The name the dump gives the kind.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::RequiredPositional => "requiredPositional",
            Self::OptionalPositional => "optionalPositional",
            Self::RequiredNamed => "requiredNamed",
            Self::OptionalNamed => "optionalNamed",
        }
    }
}

/// One parameter of a callable.
pub(super) struct Param {
    pub(super) name: String,
    pub(super) kind: ParamKind,
    pub(super) ty: Option<String>,
    pub(super) default: Option<String>,
}

/// A type parameter and its bound.
pub(super) struct TypeParam {
    pub(super) name: String,
    pub(super) bound: Option<String>,
}

/// The part a supertype plays in a declaration.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Role {
    Extends,
    Implements,
    Mixins,
    On,
}

/// Whether a constructor builds its own instance or returns another.
#[derive(Clone, Copy)]
pub(super) enum Ctor {
    Generative,
    Factory,
}

/// The badges of a member.
#[derive(Default)]
pub(super) struct Flags {
    pub(super) is_static: bool,
    pub(super) is_abstract: bool,
    pub(super) is_const: bool,
    pub(super) is_final: bool,
    pub(super) is_late: bool,
}

/// The signature of a Dart entry. A `roles` entry says what the `bases` entry at its index is.
#[derive(Default)]
pub(super) struct Sig {
    pub(super) declared: Option<Declared>,
    pub(super) source: Option<Source>,
    pub(super) deprecated: bool,
    pub(super) flags: Flags,
    pub(super) type_params: Vec<TypeParam>,
    pub(super) params: Option<Vec<Param>>,
    pub(super) returns: Option<String>,
    pub(super) ctor: Option<Ctor>,
    pub(super) ty: Option<String>,
    pub(super) init: Option<String>,
    pub(super) aliased: Option<String>,
    pub(super) roles: Vec<Role>,
}

#[cfg(test)]
#[path = "sig.test.rs"]
mod tests;
