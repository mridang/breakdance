use crate::ir::vocab::{Origin, SymbolKind, Visibility, VisibilityBasis};
use crate::model;

/// `model::Kind` to the SCIP kind. `Annotation` maps to `Attribute`; `Other` has no target.
pub fn map_kind(kind: model::Kind) -> Option<SymbolKind> {
    use model::Kind as K;
    Some(match kind {
        K::Package => SymbolKind::Package,
        K::Class => SymbolKind::Class,
        K::Interface => SymbolKind::Interface,
        K::Trait => SymbolKind::Trait,
        K::Struct => SymbolKind::Struct,
        K::Enum => SymbolKind::Enum,
        K::EnumCase => SymbolKind::EnumMember,
        K::Union => SymbolKind::Union,
        K::Protocol => SymbolKind::Protocol,
        K::Mixin => SymbolKind::Mixin,
        K::Extension => SymbolKind::Extension,
        K::TypeAlias => SymbolKind::TypeAlias,
        K::Function => SymbolKind::Function,
        K::Method => SymbolKind::Method,
        K::Constructor => SymbolKind::Constructor,
        K::Property => SymbolKind::Property,
        K::Field => SymbolKind::Field,
        K::Constant => SymbolKind::Constant,
        K::Variable => SymbolKind::Variable,
        K::Event => SymbolKind::Event,
        K::Macro => SymbolKind::Macro,
        K::Annotation => SymbolKind::Attribute,
        K::Other => return None,
    })
}

/// `model::Visibility` to the stored level. `Unknown` has no target: the row keeps NULL.
pub fn map_visibility(visibility: model::Visibility) -> Option<Visibility> {
    use model::Visibility as V;
    match visibility {
        V::Public => Some(Visibility::Public),
        V::Protected => Some(Visibility::Protected),
        V::Internal => Some(Visibility::Internal),
        V::Private => Some(Visibility::Private),
        V::Unknown => None,
    }
}

/// How the language decides visibility. The snapshot does not record this per symbol, so it is
/// set per language: Go, Python and Dart use naming; every other language here uses a keyword.
pub fn visibility_basis(language: &str) -> VisibilityBasis {
    match language {
        "go" | "python" | "dart" => VisibilityBasis::Naming,
        _ => VisibilityBasis::Keyword,
    }
}

/// `model::Origin` to the stored word. The two vocabularies are the same set of words.
pub fn map_origin(origin: model::Origin) -> Origin {
    use model::Origin as M;
    match origin {
        M::Internal => Origin::Internal,
        M::External => Origin::External,
        M::Builtin => Origin::Builtin,
        M::TypeParam => Origin::TypeParam,
        M::Unknown => Origin::Unknown,
    }
}
