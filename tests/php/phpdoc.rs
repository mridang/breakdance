//! Parser tests for the phpDocumentor reader: structure.xml and the HTML class pages.

use super_ast::languages::php::phpdoc::adapt_html;
use super_ast::languages::php::phpdoc::adapt_xml;
use super_ast::model::*;

mod fixture;
mod html {
    mod functions;
    mod property;
    mod types;
}
mod html_members;
mod html_pages;
mod xml_classes;
mod xml_members;
mod xml_snapshot;

use fixture::*;

fn snap() -> Snapshot {
    adapt_xml(FIXTURE).unwrap()
}

fn sym<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("no symbol {id}"))
}

/// One phpDocumentor class page; `stem` is the `Ns-Cls` file name the page's heading anchors carry.
fn class_page(stem: &str, kind: &str, members: &str) -> String {
    format!(
        r#"<html><body><main>
<article class="phpdocumentor-element -{kind}">
<h2 class="phpdocumentor-content__title">Cls</h2>
<aside class="phpdocumentor-element-found-in"><abbr class="phpdocumentor-element-found-in__file"
title="Cls.php">Cls.php</abbr>: <span class="phpdocumentor-element-found-in__line">3</span></aside>
<p class="phpdocumentor-summary">The class.</p>
<h3 id="toc">Table of Contents<a href="classes/{stem}.html#toc" class="headerlink"><i></i></a></h3>
</article>
{members}
</main></body></html>"#
    )
}

/// One HTML member article in the shape the phpDocumentor HTML reader reads.
const SEND: &str = r#"<article class="phpdocumentor-element -method -public">
<h4 class="phpdocumentor-element__name" id="method_send">send()<a
href="classes/Demo-Lib-Transport.html#method_send" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public</span> <span
class="phpdocumentor-signature__name">send</span><span>(</span><span
class="phpdocumentor-signature__argument"><span class="phpdocumentor-signature__argument__type"
>string&nbsp;</span><span class="phpdocumentor-signature__argument__name">$path</span></span><span
>)</span><span> : </span><span class="phpdocumentor-signature__response_type"><a
href="classes/Demo-Lib-Response.html"><abbr title="\Demo\Lib\Response"
>Response</abbr></a></span></code>
</article>"#;
