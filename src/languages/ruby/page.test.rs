//! Unit tests for `page`, kept beside the code they check.

use super::*;

/// The page of a class with one summarised method, read into its namespace.
fn namespace(body: &str) -> Namespace {
    let html = format!(
        "<html><head><title>Class: Z (YARD 0.9.45)</title></head><body>\
         <div id=\"content\"><h1>Class: Z</h1>{body}</div></body></html>"
    );
    YardPage::read(&html).namespace.expect("a class page")
}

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

/// A page's title names the YARD version, and a page that is no class page has no namespace.
#[test]
fn the_title_names_the_version_of_any_page() {
    let page = YardPage::read(
        "<html><head><title>Index &mdash; Documentation by YARD 0.9.45</title></head><body>\
         <div id=\"content\"><h1>Index</h1></div></body></html>",
    );
    assert_eq!(page.version.as_deref(), Some("0.9.45"));
    assert!(page.namespace.is_none());
}

/// A heading without a parameter list, or with an unclosed one, has no parameters.
#[test]
fn a_heading_without_a_list_has_no_params() {
    assert!(YardParam::list("  ⇒ String").is_empty());
    assert!(YardParam::list("(a, b").is_empty());
}

/// A positional parameter keeps its default.
#[test]
fn a_positional_keeps_its_default() {
    let p = YardParam::list("(loud = false)");
    assert_eq!(p[0].written, "loud");
    assert_eq!(p[0].default.as_deref(), Some("false"));
    assert_eq!(p[0].kind(), ParamKind::Positional);
}

/// A keyword parameter keeps its colon and its default, and drops an empty one.
#[test]
fn a_keyword_keeps_its_colon_and_default() {
    let p = YardParam::list("(times: 3, flag:)");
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
    let p = YardParam::list("(*rest, **opts, &blk)");
    let written: Vec<&str> = p.iter().map(|x| x.written.as_str()).collect();
    assert_eq!(written, ["*rest", "**opts", "&blk"]);
    let kinds: Vec<ParamKind> = p.iter().map(YardParam::kind).collect();
    assert_eq!(
        kinds,
        [
            ParamKind::Variadic,
            ParamKind::KeywordVariadic,
            ParamKind::Block
        ]
    );
    let names: Vec<&str> = p.iter().map(YardParam::name).collect();
    assert_eq!(names, ["rest", "opts", "blk"]);
}

/// A block's visibility comes from its summary entry, else from its heading's extras.
#[test]
fn a_block_is_visible_as_its_summary_or_its_heading_says() {
    let ns = namespace(
        "<ul class=\"summary\"><li class=\"protected deprecated\"><a href=\"#a-instance_method\">\
         a</a></li></ul><div class=\"method_details\"><h3 class=\"signature\" \
         id=\"a-instance_method\"><strong>a</strong></h3></div><div class=\"method_details\">\
         <h3 class=\"signature\" id=\"b-class_method\"><strong>b</strong> <span \
         class=\"extras\">(private)</span></h3></div>",
    );
    let blocks = ns.blocks();
    assert_eq!(blocks[0].visibility(), Some("protected"));
    assert!(blocks[0].listed_deprecated());
    assert_eq!(blocks[1].visibility(), Some("private"));
    assert_eq!(blocks[1].id("b"), "Z.b");
    assert_eq!(blocks[1].scope(), "class");
}

/// An attribute block makes a reader and a writer unless its extras say it has only one.
#[test]
fn an_attribute_makes_the_accessors_its_extras_allow() {
    let ns = namespace(
        "<div id=\"instance_attr_details\" class=\"attr_details\"><div class=\"method_details\">\
         <h3 class=\"signature\" id=\"a-instance_method\"><strong>a</strong></h3></div>\
         <div class=\"method_details\"><h3 class=\"signature\" id=\"b-instance_method\">\
         <strong>b</strong> <span class=\"extras\">(readonly)</span></h3></div></div>",
    );
    let names: Vec<Vec<String>> = ns
        .blocks()
        .iter()
        .map(|b| b.accessors().into_iter().map(|(_, n)| n).collect())
        .collect();
    assert_eq!(names, [vec!["a", "a="], vec!["b"]]);
}

/// A constant is a term whose id names it and that a definition follows.
#[test]
fn a_constant_is_a_named_term_with_a_definition() {
    let ns = namespace(
        "<dl class=\"constants\"><dt id=\"MAX-constant\">MAX</dt><dd><pre>10</pre></dd>\
         <dt id=\"other\">x</dt><dd><pre>1</pre></dd><dt id=\"LAST-constant\">LAST</dt></dl>",
    );
    let constants: Vec<(&str, Option<&str>)> =
        ns.constants().iter().map(|c| (c.name, c.value)).collect();
    assert_eq!(constants, [("MAX", Some("10"))]);
}

/// The definition terms give the file and the mixins.
#[test]
fn the_definitions_give_the_file_and_the_mixins() {
    let ns = namespace(
        "<dl><dt>Includes:</dt><dd><span class=\"object_link\">A</span>, <span \
         class=\"object_link\">B</span></dd></dl><dl><dt>Defined in:</dt><dd>\n lib/z.rb\n\
         </dd></dl>",
    );
    assert_eq!(ns.mixins("Includes:"), ["A", "B"]);
    assert_eq!(ns.file(), Some("lib/z.rb"));
    assert!(ns.mixins("Extends:").is_empty());
}

/// A namespace is located in the first file `Defined in:` names, at line 1.
#[test]
fn a_namespace_is_located_in_the_first_file_it_is_defined_in() {
    let ns = namespace(
        "<dl><dt>Defined in:</dt><dd>./lib/z.rb<span class=\"defines\">,<br/>\n lib/z/more.rb\
         </span></dd></dl>",
    );
    let (location, derived) = ns.location();
    assert_eq!(
        (location.file.as_str(), location.line),
        ("lib/z.rb", Some(1))
    );
    assert!(!derived);
}

/// A namespace no file is named for is located where the gem layout puts its name.
#[test]
fn a_namespace_without_a_file_is_located_by_its_name() {
    let (location, derived) = namespace("").location();
    assert_eq!(location.file, "lib/z.rb");
    assert!(derived);
}

/// The gem layout puts each segment of a name in snake case under `lib/`.
#[test]
fn the_gem_layout_snake_cases_each_segment() {
    assert_eq!(Namespace::snake("HTTPClient"), "http_client");
    assert_eq!(Namespace::snake("Base64Coder"), "base64_coder");
    assert_eq!(Namespace::snake("Rich"), "rich");
    assert_eq!(Namespace::snake("URI"), "uri");
}

/// A block is located where its source table says, at line 1 when the table names no line.
#[test]
fn a_block_is_located_where_its_source_table_says() {
    let ns = namespace(
        "<div class=\"method_details\"><h3 class=\"signature\" id=\"a-instance_method\">\
         <strong>a</strong></h3><table class=\"source_code\"><tr><td><pre class=\"code\">\
         <span class=\"info file\"># File 'lib/z.rb', line 12</span></pre></td></tr></table>\
         </div><div class=\"method_details\"><h3 class=\"signature\" id=\"b-instance_method\">\
         <strong>b</strong></h3><table class=\"source_code\"><tr><td><pre class=\"code\">\
         <span class=\"info file\"># File 'lib/z.rb'</span></pre></td></tr></table></div>\
         <div class=\"method_details\"><h3 class=\"signature\" id=\"c-instance_method\">\
         <strong>c</strong></h3></div>",
    );
    let located: Vec<Option<(String, Option<u32>)>> = ns
        .blocks()
        .iter()
        .map(|b| b.location().map(|l| (l.file, l.line)))
        .collect();
    let at = |line| Some(("lib/z.rb".to_string(), Some(line)));
    assert_eq!(located, [at(12), at(1), None]);
}
