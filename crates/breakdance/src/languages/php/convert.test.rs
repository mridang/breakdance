use super::*;

#[test]
fn keywords_and_numbers_render_as_php_source() {
    assert_eq!(Conversion::literal("\\null"), "null");
    assert_eq!(Conversion::literal("true"), "true");
    assert_eq!(Conversion::literal("-7"), "-7");
}

#[test]
fn other_text_is_single_quoted_with_escapes() {
    assert_eq!(Conversion::literal("it's \\x"), "'it\\'s \\\\x'");
}

#[test]
fn floats_keep_serde_json_text() {
    assert_eq!(Conversion::literal("1.0"), "1.0");
    assert_eq!(Conversion::literal("-0.0"), "-0.0");
    assert_eq!(Conversion::literal("2.5e3"), "2500.0");
    assert_eq!(Conversion::literal("1e15"), "1000000000000000.0");
    assert_eq!(Conversion::literal("1e16"), "1e+16");
    assert_eq!(Conversion::literal("1e-7"), "1e-7");
    assert_eq!(Conversion::literal("inf"), "null");
}

#[test]
fn sums_and_differences_are_left_associative() {
    assert_eq!(Conversion::sum("2 - 5 - 1"), Some(-4));
    assert_eq!(Conversion::sum("101 + 5"), Some(106));
}

#[test]
fn multiplication_binds_tighter() {
    assert_eq!(Conversion::sum("2 + 3 * 4"), Some(14));
    assert_eq!(Conversion::sum("7 * 2 + 1"), Some(15));
    assert_eq!(Conversion::sum("-7 * 2 + 1"), None);
}

#[test]
fn bare_numbers_and_foreign_characters_are_not_expressions() {
    assert_eq!(Conversion::sum("42"), None);
    assert_eq!(Conversion::sum("12 x 3"), None);
    assert_eq!(Conversion::sum("1 2"), None);
    assert_eq!(Conversion::sum("Foo::BAR"), None);
    assert_eq!(Conversion::sum("9223372036854775807 + 1"), None);
}

#[test]
fn a_class_is_kept_once_per_name_in_any_case() {
    let (kept, later) = Conversion::unique(vec!["A\\B", "C", "a\\b"], |s| s.to_string());
    assert_eq!(kept, vec!["A\\B", "C"]);
    assert_eq!(later, vec!["a\\b"]);
}

/// A class page of `name` whose header lists the given `extends` or `implements` markup.
fn class_page(name: &str, header: &str) -> Page {
    Page::read(&format!(
        r#"<html><body><article class="phpdocumentor-element -class">
<h2 class="phpdocumentor-content__title">{name} {header}</h2>
<a href="classes/{name}.html" class="headerlink"></a></article></body></html>"#
    ))
}

#[test]
fn a_header_supertype_targets_the_parent_id_in_any_case() {
    let parent = class_page("C", "");
    let child = class_page(
        "D",
        r#"<span class="phpdocumentor-element__extends">extends
<a href="classes/C.html"><abbr title="\C">C</abbr></a></span>"#,
    );
    let snapshot = Conversion::pages(&[parent, child]);
    let child = snapshot.symbols.iter().find(|s| s.id == "D").unwrap();
    assert_eq!(child.supertypes.len(), 1);
    assert_eq!(child.supertypes[0].relation, "extends");
    assert_eq!(child.supertypes[0].ty.target.as_deref(), Some("C"));
    assert!(snapshot.symbols.iter().any(|s| s.id == "C"));
}

#[test]
fn a_class_header_lists_its_extends_and_implements_names() {
    let header = r#"<span class="phpdocumentor-element__implements">implements
<a href="classes/IA.html"><abbr title="\IA">IA</abbr></a>, <a href="classes/IE.html"><abbr
title="\IE">IE</abbr></a></span>"#;
    let snapshot = Conversion::pages(&[class_page("K", header)]);
    let class = snapshot.symbols.iter().find(|s| s.id == "K").unwrap();
    let names: Vec<(&str, &str)> = class
        .supertypes
        .iter()
        .map(|s| (s.relation.as_str(), s.ty.text.as_str()))
        .collect();
    assert_eq!(names, vec![("implements", "IA"), ("implements", "IE")]);
}

#[test]
fn a_namespace_function_id_ends_in_its_parens_as_a_method_id_does() {
    let file = Page::read(
        r#"<html><body><article class="phpdocumentor-element -function">
<h4 class="phpdocumentor-element__name">changed</h4>
<a class="headerlink" href="namespaces/N1.html#function_changed"></a>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__name">changed</span>()</code></article></body></html>"#,
    );
    let snapshot = Conversion::pages(&[file]);
    let function = snapshot
        .symbols
        .iter()
        .find(|s| s.name == "changed")
        .unwrap();
    assert_eq!(function.id, "N1\\changed()");
}

#[test]
fn an_enum_case_is_read_as_a_public_constant_of_its_enum() {
    let case = r#"<article class="phpdocumentor-element -enum-case"><h4 class="phpdocumentor-element__name" id="enumcase_March">March</h4></article>"#;
    let enumeration = Page::read(&format!(
        r#"<html><body><article class="phpdocumentor-element -enum">
<h2 class="phpdocumentor-content__title">E</h2>
<a href="classes/E.html" class="headerlink"></a></article>{case}</body></html>"#
    ));
    let snapshot = Conversion::pages(&[enumeration]);
    let symbol = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "E::March")
        .unwrap();
    assert_eq!(symbol.kind, Kind::Constant);
    assert_eq!(symbol.visibility, Visibility::Public);
}

/// The `found in` aside of a page or an article.
fn found_in(file: &str, line: u32) -> String {
    format!(
        r#"<aside class="phpdocumentor-element-found-in"><abbr
class="phpdocumentor-element-found-in__file" title="{file}">x</abbr>:
<span class="phpdocumentor-element-found-in__line">{line}</span></aside>"#
    )
}

#[test]
fn a_class_and_its_members_are_located_where_they_are_found() {
    let page = Page::read(&format!(
        r#"<html><body><article class="phpdocumentor-element -class">
<h2 class="phpdocumentor-content__title">C</h2>{}
<a href="classes/C.html" class="headerlink"></a></article>
<article class="phpdocumentor-element -method">
<h4 class="phpdocumentor-element__name">own</h4>{}
<a class="headerlink" href="classes/C.html#method_own"></a>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__name">own</span>()</code></article>
<article class="phpdocumentor-element -method">
<h4 class="phpdocumentor-element__name">borrowed</h4>{}
<a class="headerlink" href="classes/C.html#method_borrowed"></a>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__name">borrowed</span>()</code></article></body></html>"#,
        found_in("src/C.php", 5),
        found_in("src/C.php", 9),
        found_in("src/T.php", 2),
    ));
    let snapshot = Conversion::pages(&[page]);
    let at = |id: &str| {
        let symbol = snapshot.symbols.iter().find(|s| s.id == id).unwrap();
        let location = symbol.location.clone().unwrap();
        (location.file, location.line)
    };
    assert_eq!(at("C"), ("src/C.php".to_string(), Some(5)));
    assert_eq!(at("C::own()"), ("src/C.php".to_string(), Some(9)));
    assert_eq!(at("C::borrowed()"), ("src/T.php".to_string(), Some(2)));
}

#[test]
fn a_symbol_of_a_page_that_names_no_file_has_no_location() {
    let snapshot = Conversion::pages(&[class_page("C", "")]);
    assert!(snapshot.symbols.iter().all(|s| s.location.is_none()));
}

/// A value phpDocumentor already shows in quotes is kept, not quoted and escaped again.
#[test]
fn a_quoted_value_is_not_escaped_again() {
    assert_eq!(
        Conversion::literal("'build/coverage/clover.xml'"),
        "'build/coverage/clover.xml'"
    );
    assert_eq!(Conversion::literal("\"a b\""), "\"a b\"");
}

#[test]
fn a_function_listed_on_several_pages_is_kept_once_and_with_its_file() {
    let function = |found: &str| {
        Page::read(&format!(
            r#"<html><body><article class="phpdocumentor-element -function">
<h4 class="phpdocumentor-element__name">gone</h4>{found}
<a class="headerlink" href="namespaces/N1.html#function_gone"></a>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__name">gone</span>()</code></article></body></html>"#
        ))
    };
    let pages = [
        function(""),
        function(&found_in("src/f.php", 3)),
        function(""),
    ];
    let snapshot = Conversion::pages(&pages);
    let kept: Vec<&Symbol> = snapshot
        .symbols
        .iter()
        .filter(|s| s.name == "gone")
        .collect();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].location.as_ref().unwrap().file, "src/f.php");
}

#[test]
fn a_namespace_constant_of_a_file_page_is_a_public_constant_with_its_value() {
    let file = Page::read(
        r#"<html><body><article class="phpdocumentor-element -file"><h2>a.php</h2></article>
<article class="phpdocumentor-element -constant -public">
<h4 class="phpdocumentor-element__name">LIMIT</h4>
<a class="headerlink" href="namespaces/n1.html#constant_LIMIT"></a>
<code class="phpdocumentor-signature phpdocumentor-code"><span
class="phpdocumentor-signature__type">mixed</span> <span
class="phpdocumentor-signature__name">LIMIT</span> = <span
class="phpdocumentor-signature__default-value">120</span></code></article></body></html>"#,
    );
    let snapshot = Conversion::pages(&[file]);
    let constant = snapshot.symbols.iter().find(|s| s.name == "LIMIT").unwrap();
    assert_eq!(constant.id, "n1\\LIMIT");
    assert_eq!(constant.kind, Kind::Constant);
    assert_eq!(constant.visibility, Visibility::Public);
    assert_eq!(constant.value.as_deref(), Some("120"));
    assert!(constant.ty.is_none());
}

#[test]
fn an_enum_case_takes_its_value_from_the_table_of_contents() {
    let case = r#"<article class="phpdocumentor-element -enum-case"><h4 class="phpdocumentor-element__name" id="enumcase_Clubs">Clubs</h4></article>"#;
    let toc = r#"<dl><dt class="phpdocumentor-table-of-contents__entry -case -"><a href="classes/E.html#enumcase_Clubs">Clubs</a> <span> &nbsp;= &#039;K&#039; </span></dt></dl>"#;
    let enumeration = Page::read(&format!(
        r#"<html><body><article class="phpdocumentor-element -enum">
<h2 class="phpdocumentor-content__title">E <span class="phpdocumentor-element__extends"> : string </span></h2>
<a href="classes/E.html" class="headerlink"></a>{toc}</article>{case}</body></html>"#
    ));
    let snapshot = Conversion::pages(&[enumeration]);
    let symbol = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "E::Clubs")
        .unwrap();
    assert_eq!(symbol.value.as_deref(), Some("'K'"));
}

#[test]
fn a_parent_the_documented_code_does_not_link_is_still_a_supertype() {
    let page = Page::read(
        r#"<html><body><article class="phpdocumentor-element -class">
<h2 class="phpdocumentor-content__title">E <span class="phpdocumentor-element__extends"> extends <abbr title="\LogicException">LogicException</abbr></span></h2>
<a href="classes/E.html" class="headerlink"></a></article></body></html>"#,
    );
    let snapshot = Conversion::pages(&[page]);
    let class = snapshot.symbols.iter().find(|s| s.id == "E").unwrap();
    let names: Vec<&str> = class
        .supertypes
        .iter()
        .map(|s| s.ty.text.as_str())
        .collect();
    assert_eq!(names, vec!["LogicException"]);
}
