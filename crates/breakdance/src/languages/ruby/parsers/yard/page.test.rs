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

/// A namespace is located in the first file `Defined in:` names, with no line.
#[test]
fn a_namespace_is_located_in_the_first_file_it_is_defined_in() {
    let ns = namespace(
        "<dl><dt>Defined in:</dt><dd>./lib/z.rb<span class=\"defines\">,<br/>\n lib/z/more.rb\
         </span></dd></dl>",
    );
    let (location, derived) = ns.location();
    assert_eq!((location.file.as_str(), location.line), ("lib/z.rb", None));
    assert!(!derived);
}

/// A namespace no file is named for is located where the gem layout puts its name.
#[test]
fn a_namespace_without_a_file_is_located_by_its_name() {
    let (location, derived) = namespace("").location();
    assert_eq!(location.file, "lib/z.rb");
    assert!(derived);
}

/// A block is located where its source table says, with no line when the table names none.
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
    let at = |line| Some(("lib/z.rb".to_string(), line));
    assert_eq!(located, [at(Some(12)), at(None), None]);
}
