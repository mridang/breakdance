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
