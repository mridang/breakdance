//! The type relations: the simple name of a written type and whether it admits null.

use breakdance::languages::dart::rules::TypeText;

#[test]
fn a_generic_type_is_named_by_its_simple_name() {
    assert_eq!(TypeText::simple_name("List<num>?"), "List");
    assert_eq!(TypeText::simple_name("Map<String, int>"), "Map");
    assert!(TypeText::admits_null("int?") && !TypeText::admits_null("int"));
}
