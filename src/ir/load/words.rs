use crate::ir::vocab::{Modifier, ParamKind, RelationKind};
use crate::model;
use serde::Serialize;

/// A modifier word as the snapshot spells it (`non-sealed`, `static`, ...). Returns `None` for
/// words with no normalised modifier (`const`, `pointer-receiver`, ...).
pub fn map_modifier(word: &str) -> Option<Modifier> {
    let normal = word.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    normal.parse().ok()
}

/// `model::ParamKind` to the stored kind. `Block`, `ByRef` and `Out` have no target.
pub fn map_param_kind(kind: model::ParamKind) -> Option<ParamKind> {
    use model::ParamKind as P;
    match kind {
        P::Positional => Some(ParamKind::PositionalOrKeyword),
        P::PositionalOnly => Some(ParamKind::PositionalOnly),
        P::KeywordOnly => Some(ParamKind::KeywordOnly),
        P::Variadic => Some(ParamKind::VarPositional),
        P::KeywordVariadic => Some(ParamKind::VarKeyword),
        P::Block | P::ByRef | P::Out => None,
    }
}

/// A supertype relation word. `conforms` (Swift) is an implementation; `includes` and `uses`
/// bring a module or trait into the type, which is a mix-in.
pub fn map_relation(word: &str) -> Option<RelationKind> {
    match word.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "extends" => Some(RelationKind::Extends),
        "implements" | "conforms" => Some(RelationKind::Implements),
        "permits" => Some(RelationKind::Permits),
        "mixes_in" | "includes" | "uses" => Some(RelationKind::MixesIn),
        "embeds" => Some(RelationKind::Embeds),
        _ => None,
    }
}

/// The word a model enum serialises to (`enum_case`, `positional_only`, ...).
pub fn model_word<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}
