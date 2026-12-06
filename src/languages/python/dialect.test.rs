//! Unit tests for `dialect`: the places a page's source blocks name.

use super::*;

/// A page with a class whose source block numbers its lines in a table, a method whose block
/// numbers them inline, a function whose block numbers none, and an attribute with no block.
const PAGE: &str = r#"
<div class="doc doc-object doc-module"><a id="pkg.mod"></a><h1>pkg.mod</h1>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-class">
<h2 id="pkg.mod.C" class="doc doc-heading"><code>C</code></h2>
<div class="doc doc-contents"><p>A class.</p>
<details class="quote"><summary>Note <code>x</code></summary><p>Not a source block.</p></details>
<details class="mkdocstrings-source"><summary>Source code in <code>src/pkg/mod.py</code></summary>
<div class="language-python highlight"><table class="highlighttable"><tr>
<td class="linenos"><div class="linenodiv"><pre><span class="normal">12</span>
<span class="normal">13</span></pre></div></td><td class="code"><pre>class C: ...</pre></td>
</tr></table></div></details>
<div class="doc doc-children">
<div class="doc doc-object doc-function">
<h3 id="pkg.mod.C.run" class="doc doc-heading"><code>run()</code></h3>
<div class="doc doc-contents">
<details class="quote"><summary>Source code in <code>src/pkg/mod.py</code></summary>
<div class="highlight"><pre><span></span><code><span class="linenos" data-linenos="20 "></span>
def run(self): ...</code></pre></div>
</details></div></div>
<div class="doc doc-object doc-attribute">
<h3 id="pkg.mod.C.x" class="doc doc-heading"><code>x</code></h3>
<div class="doc doc-contents"><p>An attribute.</p></div></div>
</div></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.mod.f" class="doc doc-heading"><code>f()</code></h2>
<div class="doc doc-contents">
<details class="quote"><summary>Source code in <code>src\pkg\mod.py</code></summary>
<div class="highlight"><pre><code>def f(): ...</code></pre></div></details></div></div>
</div></div></div>
"#;

#[test]
fn source_blocks_give_the_file_and_the_first_numbered_line() {
    let places = PyDialect::read_places(PAGE);
    let line = |file: &str, line| {
        Place::Exact(Location {
            file: file.into(),
            line: Some(line),
        })
    };
    assert_eq!(
        places,
        vec![
            ("pkg.mod.C".to_string(), line("src/pkg/mod.py", 12)),
            ("pkg.mod.C.run".to_string(), line("src/pkg/mod.py", 20)),
            (
                "pkg.mod.f".to_string(),
                Place::File("src/pkg/mod.py".into())
            ),
        ]
    );
}

#[test]
fn source_blocks_are_not_read_as_docstring_text() {
    let entries = PyDialect::read_page(PAGE).unwrap();
    let class = &entries[0].members[0];
    assert_eq!(
        class.docs.as_deref().map(|d| d.contains("Source code")),
        Some(false)
    );
}

/// A page whose function heading drops the `/` of its positional-only parameter, as the
/// signature of mkdocstrings-python 2 does, while its source block keeps it.
const SLASH_PAGE: &str = r#"
<div class="doc doc-object doc-module"><a id="pkg"></a><h1>pkg</h1>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-function">
<h2 id="pkg.a" class="doc doc-heading"><code>a(x)</code></h2>
<div class="doc doc-contents">
<details class="mkdocstrings-source"><summary>Source code in <code>pkg/__init__.py</code></summary>
<pre class="highlight"><code class="language-python">def a(x, /): ...</code></pre>
</details></div></div>
</div></div></div>
"#;

#[test]
fn heading_without_a_slash_takes_the_positional_only_marker_of_its_definition() {
    let entries = PyDialect::read_page(SLASH_PAGE).unwrap();
    let kinds: Vec<ArgKind> = entries[0].members[0]
        .sig
        .params
        .iter()
        .map(|p| p.kind)
        .collect();
    assert_eq!(kinds, vec![ArgKind::PositionalOnly]);
}

/// A page with one function whose heading is `heading` and whose source block, when `source` is
/// given, holds `source`. Without a source block the page shows the heading alone.
fn function_page(heading: &str, source: Option<&str>) -> String {
    let block = source.map_or(String::new(), |code| {
        format!(
            "<details class=\"mkdocstrings-source\"><summary>Source code in \
             <code>pkg/__init__.py</code></summary>\n<pre class=\"highlight\"><code \
             class=\"language-python\">{code}</code></pre>\n</details>"
        )
    });
    format!(
        "<div class=\"doc doc-object doc-module\"><a id=\"pkg\"></a><h1>pkg</h1>\n\
         <div class=\"doc doc-contents\"><div class=\"doc doc-children\">\n\
         <div class=\"doc doc-object doc-function\">\n\
         <h2 id=\"pkg.a\" class=\"doc doc-heading\"><code>{heading}</code></h2>\n\
         <div class=\"doc doc-contents\">{block}</div></div>\n\
         </div></div></div>"
    )
}

/// The kinds of the parameters of the one function a page holds.
fn kinds_of(page: &str) -> Vec<ArgKind> {
    PyDialect::read_page(page).unwrap()[0].members[0]
        .sig
        .params
        .iter()
        .map(|p| p.kind)
        .collect()
}

#[test]
fn a_function_with_no_source_block_leaves_its_positional_or_keyword_kinds_unknown() {
    let page = function_page("a(x, *, y)", None);
    assert_eq!(
        kinds_of(&page),
        vec![ArgKind::Unknown, ArgKind::KeywordOnly]
    );
}

#[test]
fn a_heading_that_marks_a_positional_only_parameter_settles_the_kinds_without_a_source_block() {
    let page = function_page("a(x, /, y)", None);
    assert_eq!(
        kinds_of(&page),
        vec![ArgKind::PositionalOnly, ArgKind::PositionalOrKeyword]
    );
}

#[test]
fn a_source_block_settles_a_positional_or_keyword_parameter_as_known() {
    let page = function_page("a(x)", Some("def a(x): ..."));
    assert_eq!(kinds_of(&page), vec![ArgKind::PositionalOrKeyword]);
}

#[test]
fn a_source_block_settles_a_positional_only_parameter_the_heading_drops() {
    let page = function_page("a(x)", Some("def a(x, /): ..."));
    assert_eq!(kinds_of(&page), vec![ArgKind::PositionalOnly]);
}

/// A page whose class and method sources write `@final` above their definitions, and whose
/// function writes `@typing.final` with an argument-less name and a second decorator.
const DECORATED: &str = r#"
<div class="doc doc-object doc-class">
<h2 id="pkg.mod.C" class="doc doc-heading"><code>C</code></h2>
<div class="doc doc-contents">
<details class="mkdocstrings-source"><summary>Source code in <code>src/pkg/mod.py</code></summary>
<div class="highlight"><pre><span></span><code><span class="nd">@final</span>
class C: ...</code></pre></div></details>
<div class="doc doc-children">
<div class="doc doc-object doc-function">
<h3 id="pkg.mod.C.run" class="doc doc-heading"><code>run()</code></h3>
<div class="doc doc-contents">
<details class="quote"><summary>Source code in <code>src/pkg/mod.py</code></summary>
<div class="highlight"><pre><span></span><code><span class="nd">@functools.cache</span>
<span class="nd">@typing.final</span>
def run(self): ...</code></pre></div>
</details></div></div>
</div></div></div>
"#;

#[test]
fn source_blocks_give_the_decorators_above_each_definition() {
    assert_eq!(
        PyDialect::read_decorators(DECORATED),
        vec![
            ("pkg.mod.C".to_string(), vec!["final".to_string()]),
            (
                "pkg.mod.C.run".to_string(),
                vec!["functools.cache".to_string(), "typing.final".to_string()]
            ),
        ]
    );
}

#[test]
fn a_source_block_settles_the_return_annotation_the_heading_omits() {
    let page = function_page("a()", Some("def a() -> int: ..."));
    assert_eq!(returns_of(&page), Some("int".to_string()));
}

#[test]
fn a_return_annotation_read_from_a_source_block_ends_at_the_colon_that_opens_the_body() {
    let page = function_page("a()", Some("def a() -> dict[str, int]:\n    return {}"));
    assert_eq!(returns_of(&page), Some("dict[str, int]".to_string()));
}

#[test]
fn a_heading_that_shows_a_return_annotation_keeps_it() {
    let page = function_page("a() -> str", Some("def a() -> int: ..."));
    assert_eq!(returns_of(&page), Some("str".to_string()));
}

/// The return type of the one function a page holds.
fn returns_of(page: &str) -> Option<String> {
    PyDialect::read_page(page).unwrap()[0].members[0]
        .sig
        .returns
        .clone()
}
