use super::*;

#[test]
fn an_arrow_marks_a_property_as_a_getter_or_a_setter() {
    let none: Vec<String> = vec![];
    assert!(
        MemberKind::of("instance-properties", &none, Some('\u{2192}'), true, true)
            == MemberKind::Getter
    );
    assert!(
        MemberKind::of("instance-properties", &none, Some('\u{2190}'), true, false)
            == MemberKind::Setter
    );
}

#[test]
fn a_final_property_stays_a_field() {
    let final_badge = vec!["final".to_string()];
    assert!(
        MemberKind::of(
            "instance-properties",
            &final_badge,
            Some('\u{2192}'),
            true,
            true
        ) == MemberKind::Field
    );
}

#[test]
fn a_pair_setter_keeps_the_getter_type() {
    let getter = Kind::Getter.entry("x").map_sig(|s| Sig {
        returns: Some("int".into()),
        ..s
    });
    let setter = MemberKind::pair_setter(&getter);
    assert_eq!(
        setter.sig.params.as_ref().map(|p| p[0].ty.clone()),
        Some(Some("int".to_string()))
    );
}
