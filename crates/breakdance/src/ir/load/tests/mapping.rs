use super::*;

#[test]
fn kind_mapping_covers_the_model_and_names_the_gaps() {
    assert_eq!(
        map_kind(model::Kind::EnumCase),
        Some(SymbolKind::EnumMember)
    );
    assert_eq!(
        map_kind(model::Kind::Annotation),
        Some(SymbolKind::Attribute)
    );
    assert_eq!(map_kind(model::Kind::Method), Some(SymbolKind::Method));
    assert_eq!(map_kind(model::Kind::Other), None);
}

#[test]
fn visibility_unknown_has_no_target() {
    assert_eq!(map_visibility(model::Visibility::Unknown), None);
    assert_eq!(
        map_visibility(model::Visibility::Internal),
        Some(Visibility::Internal)
    );
}

#[test]
fn origin_mapping_is_the_same_word_set() {
    for origin in [
        model::Origin::Internal,
        model::Origin::External,
        model::Origin::Builtin,
        model::Origin::TypeParam,
        model::Origin::Unknown,
    ] {
        assert_eq!(model_word(&origin), map_origin(origin).as_str());
    }
}

#[test]
fn modifier_words_normalise_or_stay_unmapped() {
    assert_eq!(map_modifier("static"), Some(Modifier::Static));
    assert_eq!(map_modifier("non-sealed"), Some(Modifier::NonSealed));
    assert_eq!(map_modifier("Override"), Some(Modifier::Override));
    assert_eq!(map_modifier("pointer-receiver"), None);
    assert_eq!(map_modifier("const"), None);
}

#[test]
fn param_and_relation_words_map_or_stay_unmapped() {
    assert_eq!(
        map_param_kind(model::ParamKind::Variadic),
        Some(ParamKind::VarPositional)
    );
    assert_eq!(map_param_kind(model::ParamKind::Block), None);
    assert_eq!(map_relation("conforms"), Some(RelationKind::Implements));
    assert_eq!(map_relation("includes"), Some(RelationKind::MixesIn));
    assert_eq!(map_relation("delegates"), None);
}

#[test]
fn basis_follows_the_language() {
    assert_eq!(visibility_basis("go"), VisibilityBasis::Naming);
    assert_eq!(visibility_basis("java"), VisibilityBasis::Keyword);
}
