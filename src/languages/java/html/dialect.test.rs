use super::*;
use crate::languages::java::dump::{MemberKind, TypeKind};

#[test]
fn page_without_a_type_signature_has_no_objects() {
    let java = Java {
        consts: Constants::default(),
    };
    let page = Page::parse("<html><body><p>index</p></body></html>");
    assert!(java.objects(&page).unwrap().is_empty());
}

#[test]
fn kinds_map_to_names() {
    assert_eq!(TypeKind::AnnotationType.name(), "ANNOTATION_TYPE");
    assert_eq!(MemberKind::RecordComponent.name(), "RECORD_COMPONENT");
}
