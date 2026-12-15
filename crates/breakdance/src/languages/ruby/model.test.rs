//! Unit tests for `model`, kept beside the code they check.

use super::*;

/// A class title names a class.
#[test]
fn a_class_title_names_a_class() {
    assert_eq!(
        Namespace::title("Class: Rich"),
        Some(("class", "Rich".to_string()))
    );
}

/// A module title names a module, with its name trimmed.
#[test]
fn a_module_title_names_a_module() {
    assert_eq!(
        Namespace::title("Module: Util "),
        Some(("module", "Util".to_string()))
    );
}

/// A name with a space in it is not a name.
#[test]
fn a_title_with_a_space_in_the_name_names_nothing() {
    assert_eq!(Namespace::title("Class: Rich Two"), None);
}

/// Any other title names no class or module.
#[test]
fn any_other_title_names_nothing() {
    assert_eq!(Namespace::title("Index (YARD 0.9)"), None);
    assert_eq!(Namespace::title("Class: "), None);
}

/// A heading without a parameter list, or with an unclosed one, has no parameters.
#[test]
fn a_heading_without_a_list_has_no_params() {
    assert!(Param::list("  ⇒ String").is_empty());
    assert!(Param::list("(a, b").is_empty());
}

/// A positional parameter keeps its default.
#[test]
fn a_positional_keeps_its_default() {
    let p = Param::list("(loud = false)");
    assert_eq!(p[0].written, "loud");
    assert_eq!(p[0].default.as_deref(), Some("false"));
    assert_eq!(p[0].kind(), ParamKind::Positional);
}

/// A keyword parameter keeps its colon and its default, and drops an empty one.
#[test]
fn a_keyword_keeps_its_colon_and_default() {
    let p = Param::list("(times: 3, flag:)");
    assert_eq!(p[0].written, "times:");
    assert_eq!(p[0].default.as_deref(), Some("3"));
    assert_eq!(p[1].written, "flag:");
    assert_eq!(p[1].default, None);
    assert_eq!(p[1].name(), "flag");
    assert_eq!(p[1].kind(), ParamKind::KeywordOnly);
}

/// Splats and blocks keep their prefix as written, and their kind names them.
#[test]
fn splats_and_blocks_keep_their_prefix() {
    let p = Param::list("(*rest, **opts, &blk)");
    let written: Vec<&str> = p.iter().map(|x| x.written.as_str()).collect();
    assert_eq!(written, ["*rest", "**opts", "&blk"]);
    let kinds: Vec<ParamKind> = p.iter().map(Param::kind).collect();
    assert_eq!(
        kinds,
        [
            ParamKind::Variadic,
            ParamKind::KeywordVariadic,
            ParamKind::Block
        ]
    );
    let names: Vec<&str> = p.iter().map(Param::name).collect();
    assert_eq!(names, ["rest", "opts", "blk"]);
}

/// The gem layout puts each segment of a name in snake case under `lib/`.
#[test]
fn the_gem_layout_snake_cases_each_segment() {
    assert_eq!(Namespace::snake("HTTPClient"), "http_client");
    assert_eq!(Namespace::snake("Base64Coder"), "base64_coder");
    assert_eq!(Namespace::snake("Rich"), "rich");
    assert_eq!(Namespace::snake("URI"), "uri");
}

/// YARD titles the page of a class that inherits from an exception class `Exception:`, and it
/// is a class.
#[test]
fn an_exception_title_names_a_class() {
    assert_eq!(
        Namespace::title("Exception: MinitestPlus::ReportError"),
        Some(("class", "MinitestPlus::ReportError".to_string()))
    );
}

/// An escaped anchor is read as the id it escapes, and a malformed escape is kept.
#[test]
fn an_escaped_anchor_is_decoded() {
    assert_eq!(
        Namespace::unescaped("skip_full%3F-instance_method"),
        "skip_full?-instance_method"
    );
    assert_eq!(Namespace::unescaped("100%-x%zz%3"), "100%-x%zz%3");
}
