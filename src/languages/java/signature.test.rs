use super::*;

#[test]
fn split_outside_ignores_separators_in_brackets_and_strings() {
    assert_eq!(
        Text::split_outside("Map<K, V>, @A(\"x, y\") int, , T", ','),
        vec!["Map<K, V>", "@A(\"x, y\") int", "T"]
    );
    assert!(Text::split_outside("", ',').is_empty());
}

#[test]
fn annotations_end_at_their_closing_parenthesis_even_with_one_quoted() {
    let (annotations, rest) = Text::take_annotations("@A @B(v = \"a ) b\") @C.D(1) int x");
    assert_eq!(annotations, vec!["@A", "@B(v = \"a ) b\")", "@C.D(1)"]);
    assert_eq!(rest, "int x");
}

#[test]
fn varargs_read_as_arrays_and_mark_the_list_variadic() {
    let (params, variadic) = Text::parameters("final java.lang.String a, @N int... rest");
    assert!(variadic);
    assert_eq!(params[0].ty, "java.lang.String");
    assert_eq!(params[1].ty, "int[]");
    assert_eq!(params[1].annotations, vec!["@N"]);
}

#[test]
fn type_parameters_keep_their_bounds() {
    let tps =
        Text::type_parameters_of_name("Box<T extends Comparable<T> & java.io.Serializable, U>");
    assert_eq!(tps[0].name, "T");
    assert_eq!(tps[0].bounds, vec!["Comparable<T>", "java.io.Serializable"]);
    assert!(tps[1].bounds.is_empty());
}

#[test]
fn implicit_modifiers_are_added_in_printed_order() {
    let words = |mods: Vec<Modifier>| {
        mods.iter()
            .map(|m| m.word().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words(Text::member_modifiers("default", MemberKind::Method, true)),
        vec!["public", "default"]
    );
    assert_eq!(
        words(Text::type_modifiers(
            "public interface",
            TypeKind::Interface,
            true
        )),
        vec!["public", "abstract", "static"]
    );
}

#[test]
fn an_enum_extends_enum_of_itself() {
    let heritage = Heritage::read("implements java.lang.Runnable", TypeKind::Enum, "demo.E");
    assert_eq!(
        heritage.superclass.as_deref(),
        Some("java.lang.Enum<demo.E>")
    );
    assert_eq!(heritage.interfaces, vec!["java.lang.Runnable"]);
}
