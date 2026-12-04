//! Javadoc HTML pages for the parser tests: a class page in the shape `javadoc -d` writes, and the
//! constants page.

pub const JAVA_LANG: &str =
    "https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang";

/// A class page in the shape `javadoc -d` writes (JDK 25); `body` goes inside `main`.
pub(crate) fn page(pkg: &str, heading: &str, body: &str) -> String {
    format!(
        r#"<html><head><meta name="description" content="declaration: package: {pkg}, x"></head>
<body><main role="main"><div class="header"><h1 title="{heading}" class="title">{heading}</h1></div>
{body}</main></body></html>"#
    )
}

pub(crate) fn shapes() -> String {
    page(
        "demo",
        "Interface Shapes",
        &format!(
            r##"<section class="class-description" id="class-description">
<dl class="notes"><dt>Type Parameters:</dt><dd><span
id="type-param-T"><code>T</code> - the element type</span></dd></dl>
<div class="type-signature"><span class="annotations"><a
href="{JAVA_LANG}/FunctionalInterface.html" title="class or interface in java.lang"
class="external-link">@FunctionalInterface</a>
</span><span class="modifiers">public interface </span><span
class="element-name type-name-label">Shapes&lt;T extends <a href="{JAVA_LANG}/Comparable.html"
title="class or interface in java.lang"
class="external-link">Comparable</a>&lt;T&gt;&gt;</span><span class="extends-implements">
extends <a href="{JAVA_LANG}/Iterable.html" title="class or interface in java.lang"
class="external-link">Iterable</a>&lt;T&gt;, <a
href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/Serializable.html"
title="class or interface in java.io" class="external-link">Serializable</a></span></div>
<div class="block">A shape API.</div>
</section>
<section class="details"><ul class="details-list">
<li><section class="field-details" id="field-detail"><ul class="member-list"><li>
<section class="detail" id="DEFAULT_COUNT"><h3>DEFAULT_COUNT</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="modifiers">static final</span>&nbsp;<span
class="return-type">int</span>&nbsp;<span class="element-name">DEFAULT_COUNT</span></div>
<div class="block">The default count.</div>
</div></section></li>
<li><section class="detail" id="BIG"><h3>BIG</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="modifiers">static final</span>&nbsp;<span
class="return-type">long</span>&nbsp;<span class="element-name">BIG</span></div>
</div></section></li></ul></section></li>
<li><section class="method-details" id="method-detail"><ul class="member-list"><li>
<section class="detail" id="area(double)"><h3>area</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="return-type">double</span>&nbsp;<span
class="element-name">area</span><wbr><span class="parameters">(double&nbsp;scale)</span>
 throws <span class="exceptions"><a
 href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/IOException.html"
 title="class or interface in java.io" class="external-link">IOException</a></span></div>
<div class="block">Area of the shape.</div>
<dl class="notes"><dt>Parameters:</dt><dd><code>scale</code> - the scale</dd><dt>Returns:</dt><dd
>the area</dd><dt>Throws:</dt><dd><code><a
href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/IOException.html"
title="class or interface in java.io" class="external-link"
>IOException</a></code> - on failure</dd></dl>
</div></section></li>
<li><section class="detail" id="all(java.lang.String...)"><h3>all</h3><div
class="horizontal-scroll">
<div class="member-signature"><span class="modifiers">default</span>&nbsp;<span
class="return-type"><a
href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/List.html"
title="class or interface in java.util" class="external-link">List</a>&lt;<a href="#type-param-T"
title="type parameter in Shapes">T</a>&gt;</span>&nbsp;<span
class="element-name">all</span><wbr><span class="parameters">(<a href="{JAVA_LANG}/String.html"
title="class or interface in java.lang" class="external-link">String</a>...&nbsp;names)</span></div>
</div></section></li>
<li><section class="detail" id="old()"><h3>old</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="annotations"><a href="{JAVA_LANG}/Deprecated.html"
title="class or interface in java.lang" class="external-link">@Deprecated</a>(<a
href="{JAVA_LANG}/Deprecated.html#since()" title="class or interface in java.lang"
class="external-link">since</a>="2.0",
<a href="{JAVA_LANG}/Deprecated.html#forRemoval()" title="class or interface in java.lang"
class="external-link">forRemoval</a>=true)
</span><span class="return-type">void</span>&nbsp;<span class="element-name">old</span>()</div>
<div class="deprecation-block"><span class="deprecated-label"
>Deprecated, for removal: This API element is subject to removal in a future version.</span></div>
</div></section></li>
<li><section class="detail" id="legacy(int,demo.Shapes.Map2)"><h3>legacy</h3><div
class="horizontal-scroll">
<div class="member-signature"><span class="return-type">int</span>&nbsp;<span
class="element-name">legacy</span><wbr><span class="parameters">(int&nbsp;a, <a
href="Shapes.Map2.html" title="interface in demo">Shapes.Map2</a>&lt;<a href="#type-param-T"
title="type parameter in Shapes">T</a>, ? super <a href="{JAVA_LANG}/Integer.html"
title="class or interface in java.lang" class="external-link">Integer</a>&gt;&nbsp;b, <a
href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Map.Entry.html"
title="interface in java.util" class="external-link">Map.Entry</a>&lt;K,V&gt;&nbsp;e, <a
href="Widget.html">Widget</a>&nbsp;w)</span></div>
<div class="deprecation-block"><span class="deprecated-label">Deprecated.</span>
<div class="deprecation-comment">use <a
href="#area(double)"><code>area(double)</code></a> instead</div>
</div>
</div></section></li></ul></section></li></ul></section>"##
        ),
    )
}

pub(crate) fn consts() -> String {
    r#"<html><body><main><section class="constants-summary" id="demo"><h2>demo.*</h2>
<ul class="block-list"><li><div class="caption"><span>demo.Shapes</span></div>
<div class="summary-table three-column-summary">
<div class="table-header col-first">Modifier and Type</div>
<div class="table-header col-second">Constant Field</div>
<div class="table-header col-last">Value</div>
<div class="col-first even-row-color"><code
id="demo.Shapes.DEFAULT_COUNT">public&nbsp;static&nbsp;final&nbsp;int</code></div>
<div class="col-second even-row-color"><code><a
href="demo/Shapes.html#DEFAULT_COUNT">DEFAULT_COUNT</a></code></div>
<div class="col-last even-row-color"><code>3</code></div>
<div class="col-first odd-row-color"><code
id="demo.Shapes.BIG">public&nbsp;static&nbsp;final&nbsp;long</code></div>
<div class="col-second odd-row-color"><code><a href="demo/Shapes.html#BIG">BIG</a></code></div>
<div class="col-last odd-row-color"><code>10L</code></div>
</div></li></ul></section></main></body></html>"#
        .to_string()
}
