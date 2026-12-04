use super::*;

#[test]
fn kinds_map_to_names() {
    assert_eq!(TypeKind::AnnotationType.name(), "ANNOTATION_TYPE");
    assert_eq!(MemberKind::RecordComponent.name(), "RECORD_COMPONENT");
    assert_eq!(Nesting::Member.name(), "MEMBER");
}

#[test]
fn heading_titles_name_their_kind() {
    assert_eq!(
        TypeKind::from_title("Interface Shapes"),
        TypeKind::Interface
    );
    assert_eq!(
        TypeKind::from_title("Annotation Interface Marker"),
        TypeKind::AnnotationType
    );
    assert_eq!(TypeKind::from_title("Class Box"), TypeKind::Class);
}

#[test]
fn modifier_words_round_trip_and_unknown_ones_rank_last() {
    assert_eq!(Modifier::from_word("non-sealed"), Modifier::NonSealed);
    assert_eq!(Modifier::NonSealed.word(), "non-sealed");
    assert_eq!(Modifier::from_word("odd").rank(), usize::MAX);
    assert!(Modifier::Public.rank() < Modifier::Static.rank());
}
