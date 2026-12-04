//! Unit tests for `class_page`, kept beside the code they check.

use super::*;

#[test]
fn a_class_title_names_a_class() {
    assert_eq!(
        PageKind::from_title("Class: Rich"),
        Some((PageKind::Class, "Rich".to_string()))
    );
}

#[test]
fn a_module_title_names_a_module() {
    assert_eq!(
        PageKind::from_title("Module: Util "),
        Some((PageKind::Module, "Util".to_string()))
    );
}

#[test]
fn a_title_with_a_space_in_the_name_names_nothing() {
    assert_eq!(PageKind::from_title("Class: Rich Two"), None);
}

#[test]
fn any_other_title_names_nothing() {
    assert_eq!(PageKind::from_title("Index (YARD 0.9)"), None);
    assert_eq!(PageKind::from_title("Class: "), None);
}
