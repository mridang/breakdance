use super::*;
use std::str::FromStr;

#[test]
fn symbol_kind_uses_scip_names_and_round_trips() {
    assert_eq!(SymbolKind::EnumMember.as_str(), "EnumMember");
    assert_eq!(SymbolKind::from_str("TypeAlias"), Ok(SymbolKind::TypeAlias));
    let every = [
        SymbolKind::Class,
        SymbolKind::Interface,
        SymbolKind::Trait,
        SymbolKind::Protocol,
        SymbolKind::Struct,
        SymbolKind::Enum,
        SymbolKind::EnumMember,
        SymbolKind::Union,
        SymbolKind::Extension,
        SymbolKind::Mixin,
        SymbolKind::TypeAlias,
        SymbolKind::Field,
        SymbolKind::Property,
        SymbolKind::Getter,
        SymbolKind::Setter,
        SymbolKind::Constant,
        SymbolKind::Variable,
        SymbolKind::Constructor,
        SymbolKind::Method,
        SymbolKind::Function,
        SymbolKind::Macro,
        SymbolKind::Attribute,
        SymbolKind::AssociatedType,
        SymbolKind::Subscript,
        SymbolKind::Delegate,
        SymbolKind::Event,
        SymbolKind::Module,
        SymbolKind::Namespace,
        SymbolKind::Package,
        SymbolKind::Parameter,
    ];
    for kind in every {
        assert_eq!(SymbolKind::from_str(kind.as_str()), Ok(kind));
        let json = serde_json::to_string(&kind).unwrap();
        assert_eq!(json, format!("\"{}\"", kind.as_str()));
    }
}

#[test]
fn static_method_is_not_a_kind() {
    assert!(SymbolKind::from_str("StaticMethod").is_err());
}

#[test]
fn modifiers_and_params_use_lower_snake_names() {
    assert_eq!(Modifier::NonSealed.as_str(), "non_sealed");
    assert_eq!(Modifier::from_str("sealed"), Ok(Modifier::Sealed));
    assert_eq!(ParamKind::VarKeyword.as_str(), "var_keyword");
    assert_eq!(RelationKind::MixesIn.as_str(), "mixes_in");
    assert_eq!(Origin::TypeParam.as_str(), "type_param");
}

#[test]
fn unknown_word_is_an_error_naming_the_vocabulary() {
    let err = Visibility::from_str("package").unwrap_err();
    assert_eq!(err.vocabulary, "Visibility");
    assert_eq!(err.word, "package");
}
