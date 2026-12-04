//! The type relations: the simple name of a written type and whether it admits null.

use super_ast::languages::dart::rules::{tname, tnull};

#[test]
fn a_generic_type_is_named_by_its_simple_name() {
    assert_eq!(tname("List<num>?"), "List");
    assert_eq!(tname("Map<String, int>"), "Map");
    assert!(tnull("int?") && !tnull("int"));
}
