//! The signature of one entry: what its kind, badges, parameters and types say, as its page shows.

use super::{Ctor, DeclSource, Flags, Kind, Param, Supertypes, TypeParam};

/// The typed signature of an entry. Declarations fill `supers`; callables fill `params` and
/// `returns`; fields fill `ty` and `init`. `declared_in` is the id prefix of the library that
/// declares a library-level entry.
#[derive(Default)]
pub(crate) struct Sig {
    pub(crate) kind: Kind,
    pub(crate) declared_in: Option<String>,
    pub(crate) source: Option<DeclSource>,
    pub(crate) deprecated: bool,
    pub(crate) flags: Flags,
    pub(crate) type_params: Vec<TypeParam>,
    pub(crate) params: Option<Vec<Param>>,
    pub(crate) returns: Option<String>,
    pub(crate) ctor: Option<Ctor>,
    pub(crate) ty: Option<String>,
    pub(crate) init: Option<String>,
    pub(crate) aliased: Option<String>,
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
