//! Unit tests for `signature`, kept beside the code they check.

use super::*;

#[test]
fn leading_annotations_split_name_prefixed_markers() {
    assert_eq!(
        leading_annotations("@Override @Deprecated(\"x\") void f()", &["@"]),
        (
            vec!["@Override".to_string(), "@Deprecated(\"x\")".to_string()],
            "void f()"
        )
    );
}

#[test]
fn leading_annotations_read_bracketed_attributes_to_their_close() {
    assert_eq!(
        leading_annotations(
            "#[derive(Debug)] #[serde(rename = \"a]\")] struct S",
            &["#["]
        ),
        (
            vec![
                "#[derive(Debug)]".to_string(),
                "#[serde(rename = \"a]\")]".to_string()
            ],
            "struct S"
        )
    );
}

#[test]
fn leading_annotations_read_csharp_attribute_brackets() {
    assert_eq!(
        leading_annotations("[Serializable] public class C", &["["]),
        (vec!["[Serializable]".to_string()], "public class C")
    );
}

#[test]
fn leading_annotations_keep_dotted_names_whole() {
    assert_eq!(
        leading_annotations("@a.b.C x", &["@"]),
        (vec!["@a.b.C".to_string()], "x")
    );
}

#[test]
fn leading_annotations_skip_leading_whitespace() {
    assert_eq!(
        leading_annotations("  @A  x", &["@"]),
        (vec!["@A".to_string()], "x")
    );
}

#[test]
fn leading_annotations_without_a_marker_return_the_text() {
    assert_eq!(leading_annotations("int x", &["@"]), (vec![], "int x"));
}

#[test]
fn leading_annotations_on_empty_text_are_empty() {
    assert_eq!(leading_annotations("", &["@"]), (vec![], ""));
}

#[test]
fn leading_annotations_with_no_name_after_the_prefix_stop() {
    assert_eq!(leading_annotations("@ x", &["@"]), (vec![], "@ x"));
}

#[test]
fn leading_annotations_with_an_unclosed_argument_list_stop() {
    assert_eq!(
        leading_annotations("@Name(args", &["@"]),
        (vec![], "@Name(args")
    );
}

#[test]
fn leading_annotations_with_no_prefixes_read_nothing() {
    assert_eq!(leading_annotations("@A x", &[]), (vec![], "@A x"));
}

#[test]
fn parameter_parts_split_at_top_level_commas() {
    assert_eq!(
        parameter_parts("int a, Map<K, V> b, (x, y) c"),
        vec!["int a", "Map<K, V> b", "(x, y) c"]
    );
}

#[test]
fn parameter_parts_trim_and_drop_empty_parts() {
    assert_eq!(parameter_parts(" a ,, b , "), vec!["a", "b"]);
}

#[test]
fn parameter_parts_of_nothing_are_empty() {
    assert!(parameter_parts("").is_empty());
}

#[test]
fn parameter_parts_keep_arrows_whole() {
    assert_eq!(parameter_parts("f: x -> y, z"), vec!["f: x -> y", "z"]);
}

#[test]
fn parameter_parts_keep_quoted_commas_whole() {
    assert_eq!(parameter_parts("\"a,b\" c, d"), vec!["\"a,b\" c", "d"]);
}

#[test]
fn angle_contents_return_the_first_group() {
    assert_eq!(angle_contents("Map<K, List<V>> m"), Some("K, List<V>"));
    assert_eq!(angle_contents("A<x> B<y>"), Some("x"));
}

#[test]
fn angle_contents_without_a_closed_group_are_none() {
    assert_eq!(angle_contents("plain"), None);
    assert_eq!(angle_contents("a<b"), None);
}

#[test]
fn type_parameters_read_java_style_bounds() {
    assert_eq!(
        type_parameters("T extends Comparable<T> & Serializable, U", "extends", '&'),
        vec![
            (
                "T".to_string(),
                vec!["Comparable<T>".to_string(), "Serializable".to_string()]
            ),
            ("U".to_string(), vec![]),
        ]
    );
}

#[test]
fn type_parameters_read_rust_style_bounds() {
    assert_eq!(
        type_parameters("T: Clone + Debug, U", ":", '+'),
        vec![
            (
                "T".to_string(),
                vec!["Clone".to_string(), "Debug".to_string()]
            ),
            ("U".to_string(), vec![]),
        ]
    );
}

#[test]
fn type_parameters_keep_commas_inside_angle_bounds() {
    assert_eq!(
        type_parameters("K extends Map<A, B>", "extends", '&'),
        vec![("K".to_string(), vec!["Map<A, B>".to_string()])]
    );
}

#[test]
fn type_parameters_of_nothing_are_empty() {
    assert!(type_parameters("", "extends", '&').is_empty());
}

#[test]
fn parameter_parts_with_splits_by_the_given_rules() {
    assert_eq!(
        parameter_parts_with("a<b, c>, d", Brackets::default()),
        vec!["a<b", "c>", "d"]
    );
    assert_eq!(
        parameter_parts_with("a<b, c>, d", Brackets::with_angles(&[])),
        vec!["a<b, c>", "d"]
    );
}

#[test]
fn angle_contents_with_uses_the_given_rules() {
    assert_eq!(
        angle_contents_with("A<B, C>", Brackets::with_angles(&[])),
        Some("B, C")
    );
    assert_eq!(angle_contents_with("A<B", Brackets::with_angles(&[])), None);
}

#[test]
fn type_parameters_with_reads_bounds_by_the_given_rules() {
    assert_eq!(
        type_parameters_with("K: Map<A, B> + Clone", ":", '+', Brackets::with_angles(&[])),
        vec![(
            "K".to_string(),
            vec!["Map<A, B>".to_string(), "Clone".to_string()]
        )]
    );
}

#[test]
fn strip_angles_removes_every_top_level_group() {
    assert_eq!(
        strip_angles("Map<K, V> + Vec<T>::Item", Brackets::with_angles(&[])),
        "Map + Vec::Item"
    );
}

#[test]
fn strip_angles_keeps_nested_groups_out_of_the_top_level_count() {
    assert_eq!(strip_angles("A<B<C>> D", Brackets::with_angles(&[])), "A D");
}

#[test]
fn strip_angles_keeps_text_from_an_unclosed_angle_on() {
    assert_eq!(strip_angles("a<b", Brackets::with_angles(&[])), "a<b");
    assert_eq!(strip_angles("plain", Brackets::with_angles(&[])), "plain");
}
