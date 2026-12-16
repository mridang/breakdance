//! Unit tests for `page`, kept beside the code they check.

use super::*;

/// The crate root page of `demo`.
const CRATE: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>demo - Rust</title></head><body class="rustdoc mod crate">"#,
    r#"</body></html>"#
);

/// The page of the function `demo::run`.
const FN: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>run in demo - Rust</title></head><body class="rustdoc fn"><pre "#,
    r#"class="rust item-decl"><code>pub fn run()</code></pre></body></html>"#
);

/// A page that rustdoc did not write reads as none.
#[test]
fn a_page_that_is_not_rustdoc_reads_as_none() {
    assert!(RustPage::read("<html><body class=\"x\"></body></html>").is_none());
}

/// An item page is named by its title and knows its kind.
#[test]
fn an_item_page_is_named_by_its_title() {
    let page = RustPage::read(FN).unwrap();
    assert_eq!((page.module.as_str(), page.name.as_str()), ("demo", "run"));
    assert_eq!(page.item().map(|(_, keyword)| keyword), Some("fn"));
    assert_eq!(page.decl("raw"), "pub fn run()");
    assert!(!page.is_root());
}

/// The crate root page is marked as the root.
#[test]
fn the_crate_root_is_marked() {
    let page = RustPage::read(CRATE).unwrap();
    assert!(page.is_root());
    assert_eq!(page.krate(), "demo");
}

/// A source link into the crate's sources gives its file under `src/` and its first line.
#[test]
fn a_source_link_gives_the_file_and_the_first_line() {
    let location = Source("../../src/demo/shapes.rs.html#31-35").location("demo");
    let location = location.unwrap();
    assert_eq!(
        (location.file.as_str(), location.line),
        ("src/shapes.rs", Some(31))
    );
}

/// A parent directory, which rustdoc spells `up`, leaves the `src/` directory.
#[test]
fn a_parent_directory_leaves_the_source_directory() {
    let location = Source("../src/demo/up/gen/out.rs.html#4").location("demo");
    assert_eq!(location.map(|l| l.file), Some("gen/out.rs".to_string()));
}

/// A source link into another crate's sources gives no location of the crate, and none at all
/// for the standard library's.
#[test]
fn a_link_into_another_crate_gives_no_location() {
    let std = "https://doc.rust-lang.org/1.96.0/src/core/any.rs.html#141";
    assert!(Source(std).location("demo").is_none());
    assert!(Source(std).located().is_none());
    assert!(
        Source("../src/other/lib.rs.html#1")
            .location("demo")
            .is_none()
    );
}

/// A link into another documented crate's sources names that crate with its file and line.
#[test]
fn a_link_into_a_documented_crate_names_the_crate_and_the_location() {
    let (krate, location) = Source("../../src/service/systemd.rs.html#58")
        .located()
        .unwrap();
    assert_eq!(
        (krate, location.file.as_str(), location.line),
        ("service", "src/systemd.rs", Some(58))
    );
}

/// An enum page whose head carries an attribute, and whose variant carries another.
const ENUM: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>Kind in demo - Rust</title></head><body class="rustdoc enum"><pre "#,
    r#"class="rust item-decl"><code><div class="code-attribute">#[non_exhaustive]</div>"#,
    r#"pub enum Kind {\n    Unit,\n<div class="code-attribute">    #[non_exhaustive]</div>"#,
    r#"    Added,\n}</code></pre>"#,
    r#"<section id="variant.Added" class="variant"><h3 class="code-header">"#,
    r#"<div class="code-attribute">#[non_exhaustive]</div>Added</h3></section>"#,
    r#"</body></html>"#
);

/// Only the attributes that open the declaration belong to the enum; a variant's attribute does
/// not, and the variant reads its own.
#[test]
fn a_variant_attribute_is_not_an_attribute_of_the_enum() {
    let page = RustPage::read(ENUM).unwrap();
    assert_eq!(page.attributes(), vec!["non_exhaustive".to_string()]);
}

/// A trait page whose one required method has docs, which rustdoc wraps in a toggle.
const TRAIT: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>Shape in demo - Rust</title></head><body class="rustdoc trait">"#,
    r#"<div class="methods">"#,
    r#"<details class="toggle method-toggle" open><summary><section id="tymethod.name" "#,
    r#"class="method"><h4 class="code-header">fn name(&amp;self) -&gt; String</h4></section>"#,
    r#"</summary><div class="docblock"><p>Display name.</p></div></details>"#,
    r#"</div></body></html>"#
);

/// A method whose docs rustdoc wraps in a toggle is still a member of the trait, so a change to
/// it is seen.
#[test]
fn a_documented_method_in_a_toggle_is_a_member() {
    let page = RustPage::read(TRAIT).unwrap();
    let ids: Vec<&str> = page
        .of("method")
        .into_iter()
        .map(|m| m.text("id"))
        .collect();
    assert_eq!(ids, vec!["tymethod.name"]);
}

/// Only a source link whose range is one line places a member on a line. A range with as many
/// lines as the declaration proves nothing: a doc comment and two fields on one line give the
/// same count.
#[test]
fn a_member_has_a_line_only_when_the_item_link_names_one_line() {
    for (anchor, line) in [
        ("3", Some(3)),
        ("3-3", Some(3)),
        ("3-7", None),
        ("3-6", None),
    ] {
        let html = format!(
            r##"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">
            <title>P in demo - Rust</title></head><body class="rustdoc struct"><main>
            <div class="main-heading"><a class="src" href="../src/demo/lib.rs.html#{anchor}">Source</a></div>
            </main></body></html>"##
        );
        let page = RustPage::read(&html).expect("a struct page");
        assert_eq!(page.member_line().and_then(|at| at.line), line, "{anchor}");
    }
}
