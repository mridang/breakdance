use super::*;

#[test]
fn page_without_a_type_signature_has_no_objects() {
    let java = Java {
        consts: BTreeMap::new(),
    };
    let page = Page::parse("<html><body><p>index</p></body></html>");
    assert!(java.objects(&page).unwrap().is_empty());
}

#[test]
fn kinds_map_to_static_names() {
    assert_eq!(static_kind("METHOD"), "METHOD");
    assert_eq!(static_kind("RECORD_COMPONENT"), "RECORD_COMPONENT");
}
