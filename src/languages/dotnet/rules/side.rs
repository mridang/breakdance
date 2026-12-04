//! The in-memory symbols the .NET rules compare: one `Member` per symbol, keyed by qualified name.

use super::hit::Hit;
use crate::ir::vocab::{SymbolKind, Visibility};
use std::collections::{BTreeMap, BTreeSet};

/// One symbol as the rules compare it.
#[derive(Debug, Clone)]
pub(crate) struct Member {
    pub(crate) qualified: String,
    pub(crate) kind: Option<SymbolKind>,
    /// The kind word a message prints: the SCIP name, or the raw word when the kind is unknown.
    pub(crate) kind_word: String,
    pub(crate) visibility: Option<Visibility>,
    pub(crate) internal: bool,
    pub(crate) parent: Option<String>,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
    /// Raw modifier keywords as the language wrote them (`abstract`, `static`, `sealed`, ...).
    pub(crate) modifiers: BTreeSet<String>,
    pub(crate) ty: Option<String>,
    /// `None` when the symbol has no signature; `Some(returns)` when it has one.
    pub(crate) signature: Option<Option<String>>,
    pub(crate) params: Vec<ParamSide>,
    pub(crate) supertypes: BTreeSet<(String, String)>,
    pub(crate) type_params: Vec<TypeParamSide>,
    /// Visibility word of a property's setter, `None` when there is no setter.
    pub(crate) setter: Option<String>,
    /// Written value of a symbol that carries one (a `const` field).
    pub(crate) value: Option<String>,
}

/// One parameter of a callable symbol.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ParamSide {
    pub(crate) name: String,
    pub(crate) optional: bool,
    pub(crate) ty: Option<String>,
    /// The raw parameter kind as the snapshot spells it (`by_ref`, `out`, `variadic`, ...).
    pub(crate) kind: String,
    /// The written default value, `None` when there is none.
    pub(crate) default: Option<String>,
}

/// One type parameter of a generic symbol, with its bounds in position order.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TypeParamSide {
    pub(crate) name: String,
    pub(crate) bounds: Vec<String>,
}

/// Every symbol of one snapshot, keyed by qualified name.
pub(crate) type Side = BTreeMap<String, Member>;

impl Member {
    /// Public or protected and not hidden: part of the API a consumer can call.
    pub(crate) fn is_api(&self) -> bool {
        matches!(
            self.visibility,
            Some(Visibility::Public | Visibility::Protected)
        ) && !self.internal
    }

    /// Reports whether the member carries the modifier keyword.
    pub(crate) fn has(&self, word: &str) -> bool {
        self.modifiers.contains(word)
    }

    /// Returns the parameter with the given name, when the member has one.
    pub(crate) fn param(&self, name: &str) -> Option<&ParamSide> {
        self.params.iter().find(|p| p.name == name)
    }

    /// A hit located at this member, with the placeholder values the rule adds.
    pub(crate) fn hit(&self, extra: Vec<(&'static str, String)>) -> Hit {
        Hit {
            symbol: self.qualified.clone(),
            kind: self.kind_word.clone(),
            file: self.file.clone(),
            line: self.line,
            extra,
        }
    }
}
