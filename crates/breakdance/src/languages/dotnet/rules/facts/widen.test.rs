//! Unit tests for the implicit conversions that keep existing .NET code compiling.

use super::argument_widens;

#[test]
fn built_in_numeric_widenings_are_argument_widenings() {
    assert!(argument_widens("int", "long"));
    assert!(argument_widens("System.Int32", "System.Int64"));
    assert!(argument_widens("char", "ushort"));
    assert!(argument_widens("float", "double"));
}

#[test]
fn narrowing_and_sign_changing_conversions_are_not_widenings() {
    assert!(!argument_widens("long", "int"));
    assert!(!argument_widens("byte", "sbyte"));
    assert!(!argument_widens("float", "int"));
    assert!(!argument_widens("int", "uint"));
}

#[test]
fn a_nullable_form_of_the_same_type_is_a_widening_of_the_argument() {
    assert!(argument_widens("int", "int?"));
    assert!(argument_widens("string", "string?"));
    assert!(!argument_widens("int?", "int"));
}

#[test]
fn unrelated_types_are_not_widenings() {
    assert!(!argument_widens("Demo.Lib.ITransport", "Demo.Lib.Other"));
}
