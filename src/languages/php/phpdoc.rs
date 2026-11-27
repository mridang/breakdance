//! phpDocumentor input: the `structure.xml` that phpDocumentor's bundled `xml` template writes
//! (`php phpDocumentor.phar -d lib -t out --template=xml`, phpDocumentor 3.10.0). This is the
//! default PHP input: the file is the tool's own output and is read as written.
//!
//! Decisions (id and origin rules follow the BetterReflection adapter in `php.rs`):
//! - Ids come from `full_name` with the leading backslash dropped: `Ns\Cls`, `Ns\Cls::m()`,
//!   `Ns\Cls::$p`, `Ns\Cls::C`, `Ns\fn()`. `name` is the short name. Two classes named `C` in
//!   `N1` and `N4` therefore keep distinct ids.
//! - The XML has no native types. A parameter's type is its `<type>` element (phpDocumentor's
//!   resolved type), and `signature.returns` is the `@return` docblock type, so a method without
//!   `@return` has no `returns`. Native return types, `static`/`readonly` on properties and
//!   variadics are not in the file and are not invented.
//! - A member with `<inherited_from>` belongs to the class that declares it and is skipped here.
//! - Docblock tags arrive as attributes (`type`, `variable`, `description`); they are rebuilt into
//!   the `@tag type $var description` text that `php.rs` already parses, so `@throws`,
//!   `@internal`, `@deprecated` and `@template` behave the same in both adapters.
//!
//! JSON: phpDocumentor has no JSON writer. A custom Twig template (`languages/php/code/extractor/phpdoc-json`)
//! is the only JSON route; its adapter is not written yet because that template has not been run.

use super::{
    Ctx, Doc, DocTag, common_namespace, deprecation, mark_type_params, ns_of, take_type,
    template_params, vis,
};
use crate::model::*;
use anyhow::{Context, Result, bail};
use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

/// A parsed XML element. Only what the adapter reads is kept.
#[derive(Default)]
struct Node {
    name: String,
    attrs: BTreeMap<String, String>,
    text: String,
    children: Vec<Node>,
}

impl Node {
    fn attr(&self, key: &str) -> &str {
        self.attrs.get(key).map_or("", String::as_str)
    }

    fn flag(&self, key: &str) -> bool {
        self.attr(key) == "true"
    }

    fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name == name)
    }

    fn child_text(&self, name: &str) -> String {
        self.child(name)
            .map(|c| c.text.trim().to_string())
            .unwrap_or_default()
    }

    fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    fn line(&self) -> u32 {
        self.attr("line").parse().unwrap_or(0)
    }
}

fn start_node(e: &BytesStart) -> Result<Node> {
    let mut node = Node {
        name: String::from_utf8_lossy(e.name().as_ref()).into_owned(),
        ..Node::default()
    };
    for a in e.attributes() {
        let a = a.context("phpdoc: malformed attribute")?;
        let key = String::from_utf8_lossy(a.key.as_ref()).into_owned();
        let value = a.normalized_value(XmlVersion::Implicit1_0)?.into_owned();
        node.attrs.insert(key, value);
    }
    Ok(node)
}

fn open(stack: &mut [Node]) -> &mut Node {
    stack.last_mut().expect("the document node is never popped")
}

/// Build the element tree. The document node is the bottom of the stack and is never popped.
fn parse_tree(input: &str) -> Result<Node> {
    let mut reader = Reader::from_str(input);
    let mut stack = vec![Node::default()];
    loop {
        match reader
            .read_event()
            .context("phpdoc: input is not well-formed XML")?
        {
            Event::Start(e) => stack.push(start_node(&e)?),
            Event::Empty(e) => {
                let n = start_node(&e)?;
                open(&mut stack).children.push(n);
            }
            Event::End(_) => {
                if stack.len() < 2 {
                    bail!("phpdoc: XML has a closing tag without an opening tag");
                }
                let n = stack.pop().expect("checked above");
                open(&mut stack).children.push(n);
            }
            Event::Text(t) => {
                let s = t.xml_content(XmlVersion::Implicit1_0)?;
                open(&mut stack).text.push_str(&s);
            }
            Event::GeneralRef(r) => {
                let text = match r.resolve_char_ref()? {
                    Some(c) => c.to_string(),
                    None => match r.decode()?.as_ref() {
                        "lt" => "<".into(),
                        "gt" => ">".into(),
                        "amp" => "&".into(),
                        "quot" => "\"".into(),
                        "apos" => "'".into(),
                        other => format!("&{other};"),
                    },
                };
                open(&mut stack).text.push_str(&text);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if stack.len() != 1 {
        let open_name = stack.last().map_or("", |n| n.name.as_str());
        bail!("phpdoc: XML ends inside <{open_name}>");
    }
    let document = stack.pop().expect("one node left");
    let root = document
        .children
        .into_iter()
        .next()
        .context("phpdoc: input has no root element")?;
    if root.name != "project" {
        bail!(
            "phpdoc: not a phpDocumentor structure.xml (root element is <{}>)",
            root.name
        );
    }
    Ok(root)
}

/// Rebuild one docblock tag as the `@name type $var description` body that `php.rs` parses.
fn doc_tag(t: &Node) -> DocTag {
    let mut parts = vec![];
    for piece in [t.attr("type"), t.attr("variable"), t.attr("description")] {
        if !piece.is_empty() {
            parts.push(piece.to_string());
        }
    }
    DocTag {
        name: t.attr("name").to_string(),
        body: parts.join(" "),
    }
}

fn docblock(owner: &Node) -> Option<Doc> {
    let d = owner.child("docblock")?;
    let mut description = d.child_text("description");
    let long = d.child_text("long-description");
    if !long.is_empty() {
        description = format!("{description}\n\n{long}").trim().to_string();
    }
    Some(Doc {
        description,
        tags: d.all("tag").map(doc_tag).collect(),
    })
}

fn set_docs(s: &mut Symbol, doc: Option<&Doc>) {
    s.deprecated = deprecation(doc, false, &[]);
    s.internal = doc.is_some_and(|d| d.tags.iter().any(|t| t.name == "internal"));
    s.docs = doc.map(|d| d.description.clone()).filter(|d| !d.is_empty());
}

fn fqsen(node: &Node) -> String {
    let full = node.child_text("full_name");
    let full = if full.is_empty() {
        format!("{}\\{}", node.attr("namespace"), node.child_text("name"))
    } else {
        full
    };
    full.trim_start_matches('\\').to_string()
}

fn location(file: &str, node: &Node) -> Option<Location> {
    Some(Location {
        file: file.to_string(),
        line: node.line(),
    })
}

fn callable(
    ctx: &Ctx,
    file: &str,
    id: String,
    kind: Kind,
    name: &str,
    parent: Option<&str>,
    node: &Node,
    ns: &str,
) -> Symbol {
    let doc = docblock(node);
    let mut s = Symbol::new(id, kind, name);
    s.parent = parent.map(String::from);
    s.visibility = vis(node.attr("visibility"));
    if node.flag("static") {
        s.modifiers.push("static".into());
    }
    if node.flag("abstract") {
        s.modifiers.push("abstract".into());
    }
    if node.flag("final") {
        s.modifiers.push("final".into());
    }
    set_docs(&mut s, doc.as_ref());
    s.location = location(file, node);

    let mut params = vec![];
    for a in node.all("argument") {
        let default = a
            .child("default")
            .map(|d| d.text.trim().to_string())
            .filter(|d| !d.is_empty());
        params.push(Param {
            name: a.child_text("name"),
            kind: if a.flag("by_reference") {
                ParamKind::ByRef
            } else {
                ParamKind::Positional
            },
            ty: a
                .child("type")
                .map(|t| ctx.type_ref(t.text.trim(), false, ns, None)),
            optional: default.is_some(),
            default,
        });
    }

    let mut returns = None;
    let mut throws: Vec<TypeRef> = vec![];
    for t in doc.iter().flat_map(|d| d.tags.iter()) {
        match t.name.as_str() {
            "return" => {
                let (ty, _) = take_type(&t.body);
                if !ty.is_empty() && returns.is_none() {
                    returns = Some(ctx.type_ref(&ty, false, ns, None));
                }
            }
            "throws" => {
                let (ty, _) = take_type(&t.body);
                if !ty.is_empty() {
                    let tr = ctx.type_ref(&ty, false, ns, Some(false));
                    if !throws.iter().any(|x| x.text == tr.text) {
                        throws.push(tr);
                    }
                }
            }
            _ => {}
        }
    }
    s.type_params = template_params(ctx, doc.as_ref(), ns);
    s.signature = Some(Signature {
        params,
        returns,
        throws,
    });
    s
}

/// Parse a phpDocumentor 3.10 `structure.xml` into a [`Snapshot`].
pub fn adapt_xml(input: &str) -> Result<Snapshot> {
    let project = parse_tree(input)?;
    let mut unresolved: Vec<Unresolved> = vec![];

    // Declarations in document order, each with the file it was found in.
    let mut decls: Vec<(&str, &Node)> = vec![];
    let mut functions: Vec<(&str, &Node)> = vec![];
    let mut constants: Vec<(&str, &Node)> = vec![];
    for file in project.all("file") {
        let path = file.attr("path");
        for node in &file.children {
            match node.name.as_str() {
                "class" | "interface" | "trait" | "enum" => decls.push((path, node)),
                "function" => functions.push((path, node)),
                "constant" => constants.push((path, node)),
                _ => {}
            }
        }
    }

    let mut seen = BTreeSet::new();
    let mut uniq: Vec<(&str, &Node, String)> = vec![];
    for (path, node) in decls {
        let fq = fqsen(node);
        if fq.is_empty() {
            unresolved.push(Unresolved {
                symbol: None,
                reason: format!("unnamed <{}> in {path} skipped", node.name),
            });
        } else if seen.insert(fq.to_ascii_lowercase()) {
            uniq.push((path, node, fq));
        } else {
            unresolved.push(Unresolved {
                symbol: Some(fq),
                reason: "declared more than once in the input; first declaration kept".into(),
            });
        }
    }

    let names: Vec<&str> = uniq.iter().map(|(_, _, fq)| fq.as_str()).collect();
    let ctx = Ctx {
        classes: uniq
            .iter()
            .map(|(_, _, fq)| (fq.to_ascii_lowercase(), fq.clone()))
            .collect(),
        package: common_namespace(&names),
    };

    let mut symbols: Vec<Symbol> = vec![];
    for (path, node, fq) in &uniq {
        let ns = ns_of(fq);
        let short = fq.rsplit('\\').next().unwrap_or(fq);
        let kind = match node.name.as_str() {
            "interface" => Kind::Interface,
            "trait" => Kind::Trait,
            "enum" => Kind::Enum,
            _ => Kind::Class,
        };
        let doc = docblock(node);
        let mut cs = Symbol::new(fq.clone(), kind, short);
        cs.visibility = Visibility::Public;
        if kind == Kind::Class && node.flag("abstract") {
            cs.modifiers.push("abstract".into());
        }
        if node.flag("final") {
            cs.modifiers.push("final".into());
        }
        set_docs(&mut cs, doc.as_ref());
        cs.location = location(path, node);
        cs.type_params = template_params(&ctx, doc.as_ref(), ns);
        for e in node.all("extends") {
            cs.supertypes.push(Supertype {
                relation: "extends".into(),
                ty: ctx.type_ref(e.text.trim(), false, ns, Some(false)),
            });
        }
        for i in node.all("implements") {
            cs.supertypes.push(Supertype {
                relation: "implements".into(),
                ty: ctx.type_ref(i.text.trim(), false, ns, Some(false)),
            });
        }
        symbols.push(cs);

        for m in node.children.iter() {
            if m.child("inherited_from").is_some() {
                continue;
            }
            match m.name.as_str() {
                "method" => {
                    let name = m.child_text("name");
                    let kind = if name == "__construct" {
                        Kind::Constructor
                    } else {
                        Kind::Method
                    };
                    let id = format!("{fq}::{name}()");
                    let s = callable(&ctx, path, id, kind, &name, Some(fq.as_str()), m, ns);
                    symbols.push(s);
                }
                "property" => {
                    let name = m.child_text("name");
                    let doc = docblock(m);
                    let mut s = Symbol::new(format!("{fq}::${name}"), Kind::Property, &name);
                    s.parent = Some(fq.clone());
                    s.visibility = vis(m.attr("visibility"));
                    set_docs(&mut s, doc.as_ref());
                    s.location = location(path, m);
                    s.ty = doc.as_ref().and_then(|d| {
                        d.tags
                            .iter()
                            .find(|t| t.name == "var")
                            .map(|t| take_type(&t.body).0)
                            .filter(|t| !t.is_empty())
                            .map(|t| ctx.type_ref(&t, false, ns, None))
                    });
                    s.value = m
                        .child("default")
                        .map(|d| d.text.trim().to_string())
                        .filter(|d| !d.is_empty());
                    symbols.push(s);
                }
                "constant" => {
                    let name = m.child_text("name");
                    let doc = docblock(m);
                    let mut s = Symbol::new(format!("{fq}::{name}"), Kind::Constant, &name);
                    s.parent = Some(fq.clone());
                    s.visibility = vis(m.attr("visibility"));
                    set_docs(&mut s, doc.as_ref());
                    s.location = location(path, m);
                    s.value = Some(m.child_text("value")).filter(|v| !v.is_empty());
                    symbols.push(s);
                }
                _ => {}
            }
        }
    }

    for (path, node) in functions {
        let fq = fqsen(node);
        let short = fq.rsplit('\\').next().unwrap_or(&fq).to_string();
        let ns = ns_of(&fq);
        let id = format!("{fq}()");
        let mut s = callable(&ctx, path, id, Kind::Function, &short, None, node, ns);
        s.visibility = Visibility::Public;
        symbols.push(s);
    }
    for (path, node) in constants {
        let fq = fqsen(node);
        let short = fq.rsplit('\\').next().unwrap_or(&fq).to_string();
        let doc = docblock(node);
        let mut s = Symbol::new(fq.clone(), Kind::Constant, &short);
        s.visibility = Visibility::Public;
        set_docs(&mut s, doc.as_ref());
        s.location = location(path, node);
        s.value = Some(node.child_text("value")).filter(|v| !v.is_empty());
        symbols.push(s);
    }

    mark_type_params(&mut symbols);
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.push(Unresolved {
        symbol: None,
        reason: "phpDocumentor XML has no native types: returns come from @return only, and property static/readonly flags are not in the file".into(),
    });
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));

    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "php".into(),
        package: ctx.package,
        source: SourceInfo {
            tool: "phpDocumentor".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved,
    })
}

/// phpDocumentor HTML: one page per class (`classes/Ns-Cls.html`, from `phpdoc -t out`). The page
/// names its own class only through its `classes/<Ns-Cls>.html` heading anchors; PHP identifiers
/// never contain `-`, so the dashed form maps back to `Ns\Cls` without loss. The pages are read into
/// the BetterReflection-shaped input of `php::adapt`, so the JSON and HTML paths share one builder.
///
/// Gaps (not in the rendered page, so not invented): `@internal` classes are not generated at all,
/// attributes and docblock `@param`/`@return` types are absent, `readonly` and promoted flags are
/// not shown, and extends, implements, traits and enum cases are not read from HTML.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    if pages.is_empty() {
        bail!("php HTML input needs at least one class page");
    }
    let mut classes = Vec::with_capacity(pages.len());
    for (i, page) in pages.iter().enumerate() {
        classes.push(html::read_class(page).with_context(|| format!("php HTML page {}", i + 1))?);
    }
    let input = json!({ "tool": "phpDocumentor", "classes": classes });
    let mut snap = super::adapt(&input.to_string())?;
    snap.source = SourceInfo {
        tool: "phpDocumentor".into(),
        tool_version: None,
        format_version: Some("phpdocumentor-html".into()),
    };
    snap.unresolved.push(Unresolved {
        symbol: None,
        reason: "phpDocumentor HTML omits @internal classes, attributes, docblock types, readonly and promoted flags; extends, implements, traits and enum cases are not read from HTML".into(),
    });
    Ok(snap)
}

mod html {
    use anyhow::{Context, Result};
    use scraper::{ElementRef, Html, Node, Selector};
    use serde_json::{Value, json};

    fn sel(s: &str) -> Selector {
        Selector::parse(s).expect("static selector")
    }

    fn classes(e: &ElementRef) -> Vec<String> {
        e.value()
            .attr("class")
            .unwrap_or("")
            .split_whitespace()
            .map(str::to_string)
            .collect()
    }

    fn has(e: &ElementRef, token: &str) -> bool {
        classes(e).iter().any(|c| c == token)
    }

    fn norm_text(e: ElementRef) -> String {
        e.text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Text of a type or signature fragment; a `<abbr title="\Ns\C">` gives the FQCN, not its label.
    fn type_text(e: ElementRef) -> String {
        let mut out = String::new();
        for child in e.children() {
            match child.value() {
                Node::Text(t) => out.push_str(t),
                Node::Element(el) if el.name() == "abbr" && el.attr("title").is_some() => {
                    out.push_str(el.attr("title").unwrap_or_default());
                }
                Node::Element(_) => {
                    if let Some(inner) = ElementRef::wrap(child) {
                        out.push_str(&type_text(inner));
                    }
                }
                _ => {}
            }
        }
        normalize_type(&out)
    }

    /// `? \Ns\A | null` becomes `?Ns\A|null`: whitespace (including NBSP) dropped, leading `\` removed.
    fn normalize_type(raw: &str) -> String {
        let t: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
        let (q, rest) = match t.strip_prefix('?') {
            Some(r) => ("?", r.to_string()),
            None => ("", t.clone()),
        };
        let parts: Vec<String> = rest
            .split('|')
            .map(|p| p.trim_start_matches('\\').to_string())
            .collect();
        format!("{q}{}", parts.join("|"))
    }

    fn ty(text: &str) -> Option<Value> {
        if text.is_empty() {
            return None;
        }
        let nullable =
            text.starts_with('?') || text.split('|').any(|p| p.eq_ignore_ascii_case("null"));
        Some(json!({ "type": text, "nullable": nullable }))
    }

    /// Literal default from the page: JSON for numbers and booleans, otherwise the source text.
    fn literal(src: &str) -> Value {
        match src {
            "null" => Value::Null,
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            _ => src
                .parse::<i64>()
                .map(Value::from)
                .or_else(|_| src.parse::<f64>().map(|f| json!(f)))
                .unwrap_or_else(|_| Value::String(src.to_string())),
        }
    }

    /// FQCN from the class's own heading anchor (`a.headerlink` to `classes/Ns-Cls.html#...`).
    fn page_fqcn(doc: &Html) -> Option<String> {
        doc.select(&sel("a.headerlink")).find_map(|a| {
            let href = a.value().attr("href")?;
            let rest = href.strip_prefix("classes/")?;
            let stem = rest.split('.').next()?;
            (!stem.is_empty()).then(|| stem.replace('-', "\\"))
        })
    }

    fn member_kind(e: &ElementRef) -> Option<&'static str> {
        ["method", "property", "constant"]
            .into_iter()
            .find(|k| has(e, &format!("-{k}")))
            .map(|k| match k {
                "method" => "method",
                "property" => "property",
                _ => "constant",
            })
    }

    fn visibility(e: &ElementRef) -> &'static str {
        ["public", "protected", "private"]
            .into_iter()
            .find(|v| has(e, &format!("-{v}")))
            .unwrap_or("public")
    }

    fn doc_comment(e: Option<ElementRef>) -> Value {
        match e.map(norm_text).filter(|s| !s.is_empty()) {
            Some(s) => json!(format!("/** {s} */")),
            None => Value::Null,
        }
    }

    fn found_in(e: Option<ElementRef>) -> (Option<String>, Option<u64>) {
        let Some(e) = e else { return (None, None) };
        let file = e
            .select(&sel(".phpdocumentor-element-found-in__file"))
            .next()
            .and_then(|f| f.value().attr("title").map(str::to_string));
        let line = e
            .select(&sel(".phpdocumentor-element-found-in__line"))
            .next()
            .and_then(|l| norm_text(l).parse::<u64>().ok());
        (file, line)
    }

    pub(super) fn read_class(page: &str) -> Result<Value> {
        let doc = Html::parse_document(page);
        let name =
            page_fqcn(&doc).context("no classes/<Ns-Cls>.html heading anchor names the class")?;
        let article = sel("article");
        let class_art = doc
            .select(&article)
            .find(|a| {
                ["-class", "-interface", "-trait", "-enum"]
                    .iter()
                    .any(|t| has(a, t))
            })
            .context("no class article in the page")?;
        let kind = ["class", "interface", "trait", "enum"]
            .into_iter()
            .find(|k| has(&class_art, &format!("-{k}")))
            .unwrap_or("class");

        // Class-level labels and the summary come before the first member in document order.
        let mut is_abstract = false;
        let mut is_final = false;
        for node in doc.select(&sel("article, div.phpdocumentor-label")) {
            if node.value().name() == "article" && member_kind(&node).is_some() {
                break;
            }
            if node.value().name() == "div" {
                let flat: String = norm_text(node)
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>()
                    .to_lowercase();
                is_abstract |= flat.contains("abstractyes");
                is_final |= flat.contains("finalyes");
            }
        }
        let summary = doc.select(&sel("p.phpdocumentor-summary")).next();
        let (file, _) = found_in(
            doc.select(&sel("aside.phpdocumentor-element-found-in"))
                .next(),
        );

        let mut constants = vec![];
        let mut properties = vec![];
        let mut methods = vec![];
        for m in doc.select(&article) {
            let Some(mk) = member_kind(&m) else { continue };
            let sig = m.select(&sel("code.phpdocumentor-signature")).next();
            let sig_name = sig
                .and_then(|s| {
                    s.select(&sel(".phpdocumentor-signature__name"))
                        .next()
                        .map(norm_text)
                })
                .or_else(|| {
                    m.select(&sel(".phpdocumentor-element__name"))
                        .next()
                        .map(norm_text)
                })
                .context("member without a name")?;
            let head = sig
                .map(|s| norm_text(s))
                .and_then(|t| t.split(sig_name.as_str()).next().map(str::to_string))
                .unwrap_or_default();
            let words: Vec<&str> = head.split_whitespace().collect();
            let flag = |w: &str| words.contains(&w);
            let sum = m.select(&sel("p.phpdocumentor-summary")).next();
            let (_, line) = found_in(
                m.select(&sel("aside.phpdocumentor-element-found-in"))
                    .next(),
            );
            let deprecated = has(&m, "deprecated")
                || m.select(&sel(".phpdocumentor-label"))
                    .any(|l| norm_text(l).to_lowercase().contains("deprecated"));
            let vis = visibility(&m);
            match mk {
                "method" => {
                    let sig_ret = sig.and_then(|s| {
                        s.select(&sel(".phpdocumentor-signature__response_type"))
                            .next()
                    });
                    // phpDocumentor prints `mixed` for a constructor with no declared return type.
                    let ret = if sig_name == "__construct" {
                        None
                    } else {
                        sig_ret.and_then(|r| ty(&type_text(r)))
                    };
                    let mut params = vec![];
                    if let Some(s) = sig {
                        for (i, a) in s
                            .select(&sel(".phpdocumentor-signature__argument"))
                            .enumerate()
                        {
                            let full = norm_text(a);
                            let pname = a
                                .select(&sel(".phpdocumentor-signature__argument__name"))
                                .next()
                                .map(norm_text)
                                .unwrap_or_default()
                                .trim_start_matches('$')
                                .to_string();
                            let ptype = a
                                .select(&sel(".phpdocumentor-signature__argument__type"))
                                .next()
                                .map(type_text)
                                .unwrap_or_default();
                            let default = a.text().collect::<String>();
                            let raw_default = default
                                .split_once('=')
                                .map(|(_, d)| d.trim().trim_end_matches(']').trim().to_string());
                            let raw_default = raw_default.filter(|d| !d.is_empty());
                            params.push(json!({
                                "name": pname,
                                "position": i,
                                "type": ty(&ptype),
                                "optional": full.contains('[') || raw_default.is_some(),
                                "variadic": full.contains("..."),
                                "byRef": full.contains('&'),
                                "promoted": false,
                                "default": raw_default.map(|d| json!({ "const": d })),
                                "attributes": [],
                            }));
                        }
                    }
                    methods.push(json!({
                        "name": sig_name.clone(),
                        "visibility": vis,
                        "static": flag("static"),
                        "abstract": flag("abstract") || kind == "interface",
                        "final": flag("final"),
                        "returnByRef": false,
                        "returnType": ret,
                        "parameters": params,
                        "docComment": doc_comment(sum),
                        "deprecated": deprecated,
                        "attributes": [],
                        "line": line,
                        "synthetic": false,
                    }));
                }
                "property" => {
                    let pty = sig
                        .and_then(|s| s.select(&sel(".phpdocumentor-signature__type")).next())
                        .map(type_text)
                        .unwrap_or_default();
                    let pdef = sig
                        .and_then(|s| {
                            s.select(&sel(".phpdocumentor-signature__default-value"))
                                .next()
                        })
                        .map(norm_text);
                    properties.push(json!({
                        "name": sig_name.trim_start_matches('$'),
                        "visibility": vis,
                        "static": flag("static"),
                        "readonly": flag("readonly"),
                        "promoted": false,
                        "type": ty(&pty),
                        "hasDefault": pdef.is_some(),
                        "default": pdef.map(|d| literal(&d)).unwrap_or(Value::Null),
                        "docComment": doc_comment(sum),
                        "deprecated": deprecated,
                        "attributes": [],
                    }));
                }
                _ => {
                    let cty = sig
                        .and_then(|s| s.select(&sel(".phpdocumentor-signature__type")).next())
                        .map(type_text)
                        .unwrap_or_default();
                    let cval = sig
                        .and_then(|s| {
                            s.select(&sel(".phpdocumentor-signature__default-value"))
                                .next()
                        })
                        .map(norm_text)
                        .unwrap_or_default();
                    constants.push(json!({
                        "name": sig_name,
                        "visibility": vis,
                        "final": flag("final"),
                        "type": ty(&cty),
                        "value": literal(&cval),
                        "docComment": doc_comment(sum),
                        "deprecated": deprecated,
                        "attributes": [],
                    }));
                }
            }
        }

        Ok(json!({
            "name": name,
            "kind": kind,
            "abstract": is_abstract,
            "final": is_final,
            "readonly": false,
            "file": file,
            "extends": null,
            "implements": [],
            "traits": [],
            "docComment": doc_comment(summary),
            "attributes": [],
            "deprecated": false,
            "backingType": null,
            "cases": [],
            "constants": constants,
            "properties": properties,
            "methods": methods,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shaped like phpDocumentor 3.10 `structure.xml`: a `file` holds declarations, a class holds
    /// its members, and every member carries its own docblock.
    const FIXTURE: &str = r#"<?xml version="1.0"?>
<project name="Documentation">
  <file path="One.php" hash="a">
    <class final="true" abstract="false" namespace="\N1" line="3">
      <name>C</name>
      <full_name>\N1\C</full_name>
      <docblock line="3"><description>First &amp; only &lt;one&gt;.</description><long-description></long-description></docblock>
      <implements>\N1\Iface</implements>
      <extends>\N1\Base</extends>
      <constant namespace="\N1\C" line="2" visibility="public">
        <name>K</name><full_name>\N1\C::K</full_name><value>3</value>
        <docblock line="2"><description></description><long-description></long-description></docblock>
      </constant>
      <property namespace="\N1\C" line="4" visibility="private">
        <name>x</name><full_name>\N1\C::$x</full_name><default>null</default>
        <docblock line="4"><description></description><long-description></long-description>
          <tag name="var" description="the count" type="?int"/></docblock>
      </property>
      <method final="false" abstract="false" static="true" namespace="\N1\C" line="5" visibility="public" returnByReference="false">
        <name>make</name><full_name>\N1\C::make()</full_name><value></value>
        <argument line="5" by_reference="false">
          <name>count</name><default>0</default><type>int</type>
        </argument>
        <argument line="5" by_reference="true">
          <name>sink</name><default></default><type>array&lt;string,string&gt;</type>
        </argument>
        <docblock line="5"><description>Build one.</description><long-description></long-description>
          <tag name="param" description="how many" variable="count" type="int"/>
          <tag name="return" description="the instance" type="\N1\C|null"/>
          <tag name="throws" description="when bad" type="\RuntimeException"/>
          <tag name="deprecated" description="4.0 use other()"/>
        </docblock>
      </method>
      <method final="false" abstract="false" static="false" namespace="\N1\Base" line="9" visibility="public" returnByReference="false">
        <name>inherited</name><full_name>\N1\Base::inherited()</full_name><value></value>
        <inherited_from>\N1\Base</inherited_from>
        <docblock line="9"><description></description><long-description></long-description></docblock>
      </method>
    </class>
  </file>
  <file path="Four.php" hash="b">
    <class final="false" abstract="true" namespace="\N4" line="7">
      <name>C</name>
      <full_name>\N4\C</full_name>
      <docblock line="7"><description></description><long-description></long-description>
        <tag name="internal" description=""/></docblock>
      <method final="false" abstract="true" static="false" namespace="\N4\C" line="8" visibility="protected" returnByReference="false">
        <name>__construct</name><full_name>\N4\C::__construct()</full_name><value></value>
        <docblock line="8"><description></description><long-description></long-description>
          <tag name="template" description="T of \N4\Base"/></docblock>
      </method>
    </class>
  </file>
</project>
"#;

    fn snap() -> Snapshot {
        adapt_xml(FIXTURE).unwrap()
    }

    fn sym<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("no symbol {id}"))
    }

    #[test]
    fn same_short_name_in_two_namespaces_keeps_two_ids() {
        let s = snap();
        let classes: Vec<(&str, &str)> = s
            .symbols
            .iter()
            .filter(|x| x.kind == Kind::Class)
            .map(|x| (x.id.as_str(), x.name.as_str()))
            .collect();
        assert_eq!(classes, [("N1\\C", "C"), ("N4\\C", "C")]);
    }

    #[test]
    fn class_flags_docs_and_supertypes() {
        let s = snap();
        let c = sym(&s, "N1\\C");
        assert_eq!(c.modifiers, ["final"]);
        assert_eq!(c.docs.as_deref(), Some("First & only <one>."));
        let rels: Vec<(&str, &str)> = c
            .supertypes
            .iter()
            .map(|x| (x.relation.as_str(), x.ty.text.as_str()))
            .collect();
        assert_eq!(
            rels,
            [("extends", "\\N1\\Base"), ("implements", "\\N1\\Iface")]
        );
        assert_eq!(c.location.as_ref().map(|l| l.line), Some(3));
        assert_eq!(
            c.location.as_ref().map(|l| l.file.as_str()),
            Some("One.php")
        );
    }

    #[test]
    fn internal_class_is_marked() {
        let s = snap();
        assert!(sym(&s, "N4\\C").internal);
    }

    #[test]
    fn method_params_returns_and_throws_come_from_the_xml() {
        let s = snap();
        let m = sym(&s, "N1\\C::make()");
        assert_eq!(m.kind, Kind::Method);
        assert_eq!(m.parent.as_deref(), Some("N1\\C"));
        assert_eq!(m.modifiers, ["static"]);
        let sig = m.signature.as_ref().expect("signature");
        let names: Vec<&str> = sig.params.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["count", "sink"]);
        assert_eq!(
            sig.params[0].ty.as_ref().map(|t| t.text.as_str()),
            Some("int")
        );
        assert_eq!(sig.params[0].default.as_deref(), Some("0"));
        assert!(sig.params[0].optional);
        assert_eq!(sig.params[1].kind, ParamKind::ByRef);
        assert_eq!(
            sig.params[1].ty.as_ref().map(|t| t.text.as_str()),
            Some("array<string,string>")
        );
        let ret = sig.returns.as_ref().expect("returns from @return");
        assert_eq!(ret.text, "\\N1\\C|null");
        assert_eq!(ret.nullable, Some(true));
        assert_eq!(sig.throws.len(), 1);
        assert_eq!(sig.throws[0].text, "\\RuntimeException");
        assert_eq!(
            m.deprecated.as_ref().and_then(|d| d.since.as_deref()),
            Some("4.0")
        );
    }

    #[test]
    fn property_constant_and_constructor() {
        let s = snap();
        let p = sym(&s, "N1\\C::$x");
        assert_eq!(p.kind, Kind::Property);
        assert_eq!(p.visibility, Visibility::Private);
        assert_eq!(p.ty.as_ref().map(|t| t.text.as_str()), Some("?int"));
        let k = sym(&s, "N1\\C::K");
        assert_eq!(k.kind, Kind::Constant);
        assert_eq!(k.value.as_deref(), Some("3"));
        let ctor = sym(&s, "N4\\C::__construct()");
        assert_eq!(ctor.kind, Kind::Constructor);
        assert_eq!(ctor.visibility, Visibility::Protected);
        assert_eq!(ctor.type_params.len(), 1);
        assert_eq!(ctor.type_params[0].name, "T");
    }

    #[test]
    fn inherited_members_belong_to_the_declaring_class() {
        let s = snap();
        assert!(s.symbols.iter().all(|x| x.id != "N1\\C::inherited()"));
    }

    #[test]
    fn types_are_resolved_against_the_package() {
        let s = snap();
        let sig = sym(&s, "N1\\C::make()").signature.clone().unwrap();
        let ret = sig.returns.unwrap();
        assert_eq!(ret.args.len(), 2);
        assert_eq!(ret.args[0].origin, Origin::Internal);
        assert_eq!(ret.args[0].target.as_deref(), Some("N1\\C"));
        assert_eq!(sig.throws[0].origin, Origin::Builtin);
    }

    #[test]
    fn the_snapshot_says_what_the_xml_cannot_hold() {
        let s = snap();
        assert_eq!(s.source.tool, "phpDocumentor");
        assert!(
            s.unresolved
                .iter()
                .any(|u| u.reason.contains("no native types"))
        );
    }

    #[test]
    fn a_duplicate_declaration_is_reported_and_the_first_kept() {
        let xml = FIXTURE.replace(
            "<full_name>\\N4\\C</full_name>",
            "<full_name>\\N1\\C</full_name>",
        );
        let s = adapt_xml(&xml).unwrap();
        assert_eq!(s.symbols.iter().filter(|x| x.id == "N1\\C").count(), 1);
        assert!(
            s.unresolved
                .iter()
                .any(|u| u.symbol.as_deref() == Some("N1\\C"))
        );
    }

    #[test]
    fn other_xml_and_broken_xml_error() {
        let e = adapt_xml("<?xml version=\"1.0\"?><root/>").unwrap_err();
        assert!(
            e.to_string().contains("not a phpDocumentor structure.xml"),
            "{e}"
        );
        assert!(adapt_xml("<project><file>").is_err());
        assert!(adapt_xml("<project></file>").is_err());
        assert!(adapt_xml("").is_err());
    }

    /// One phpDocumentor class page; `stem` is the `Ns-Cls` file name the page's heading anchors carry.
    fn class_page(stem: &str, kind: &str, members: &str) -> String {
        format!(
            r#"<html><body><main>
<article class="phpdocumentor-element -{kind}">
<h2 class="phpdocumentor-content__title">Cls</h2>
<aside class="phpdocumentor-element-found-in"><abbr class="phpdocumentor-element-found-in__file" title="Cls.php">Cls.php</abbr>: <span class="phpdocumentor-element-found-in__line">3</span></aside>
<p class="phpdocumentor-summary">The class.</p>
<h3 id="toc">Table of Contents<a href="classes/{stem}.html#toc" class="headerlink"><i></i></a></h3>
</article>
{members}
</main></body></html>"#
        )
    }

    const SEND: &str = r#"<article class="phpdocumentor-element -method -public">
<h4 class="phpdocumentor-element__name" id="method_send">send()<a href="classes/Demo-Lib-Transport.html#method_send" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span class="phpdocumentor-signature__visibility">public</span> <span class="phpdocumentor-signature__name">send</span><span>(</span><span class="phpdocumentor-signature__argument"><span class="phpdocumentor-signature__argument__type">string&nbsp;</span><span class="phpdocumentor-signature__argument__name">$path</span></span><span>)</span><span> : </span><span class="phpdocumentor-signature__response_type"><a href="classes/Demo-Lib-Response.html"><abbr title="\Demo\Lib\Response">Response</abbr></a></span></code>
</article>"#;

    #[test]
    fn html_namespace_collision_keeps_full_names() {
        let a = class_page("N1-C", "class", "");
        let b = class_page("N4-C", "class", "");
        let s = adapt_html(&[&a, &b]).unwrap();
        let ids: Vec<&str> = s.symbols.iter().map(|x| x.id.as_str()).collect();
        assert!(ids.contains(&"N1\\C") && ids.contains(&"N4\\C"), "{ids:?}");
        assert!(
            !s.unresolved
                .iter()
                .any(|u| u.reason.contains("duplicate class"))
        );
    }

    #[test]
    fn html_interface_method_is_abstract_and_typed_from_the_signature() {
        let page = class_page("Demo-Lib-Transport", "interface", SEND);
        let s = adapt_html(&[&page]).unwrap();
        assert_eq!(
            s.source.format_version.as_deref(),
            Some("phpdocumentor-html")
        );
        let send = s
            .symbols
            .iter()
            .find(|x| x.id == "Demo\\Lib\\Transport::send()")
            .expect("send symbol");
        assert_eq!(send.ext["abstract"], true);
        let sig = send.signature.as_ref().unwrap();
        assert_eq!(sig.params[0].name, "path");
        assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "string");
    }

    #[test]
    fn html_constructor_without_a_declared_return_has_none() {
        let ctor = r#"<article class="phpdocumentor-element -method -public">
<h4 class="phpdocumentor-element__name" id="method___construct">__construct()<a href="classes/Demo-Lib-Client.html#method___construct" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span class="phpdocumentor-signature__visibility">public</span> <span class="phpdocumentor-signature__name">__construct</span><span>(</span><span>)</span><span> : </span><span class="phpdocumentor-signature__response_type">mixed</span></code>
</article>"#;
        let page = class_page("Demo-Lib-Client", "class", ctor);
        let s = adapt_html(&[&page]).unwrap();
        let c = s
            .symbols
            .iter()
            .find(|x| x.id == "Demo\\Lib\\Client::__construct()")
            .expect("constructor");
        assert!(c.signature.as_ref().unwrap().returns.is_none());
    }

    #[test]
    fn html_optional_parameter_keeps_its_default() {
        let member = r#"<article class="phpdocumentor-element -method -public">
<h4 class="phpdocumentor-element__name" id="method___construct">__construct()<a href="classes/Demo-Lib-Response.html#method___construct" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span class="phpdocumentor-signature__visibility">public</span> <span class="phpdocumentor-signature__name">__construct</span><span>(</span><span class="phpdocumentor-signature__argument"><span>[</span><span class="phpdocumentor-signature__argument__type">int&nbsp;</span><span class="phpdocumentor-signature__argument__name">$status</span><span> = </span><span>200</span><span>]</span></span><span>)</span></code>
</article>"#;
        let page = class_page("Demo-Lib-Response", "class", member);
        let s = adapt_html(&[&page]).unwrap();
        let c = s
            .symbols
            .iter()
            .find(|x| x.id == "Demo\\Lib\\Response::__construct()")
            .expect("constructor");
        let p = &c.signature.as_ref().unwrap().params[0];
        assert!(p.optional);
        assert_eq!(p.default.as_deref(), Some("200"));
        assert_eq!(p.ty.as_ref().unwrap().text, "int");
    }

    #[test]
    fn html_input_errors_when_it_cannot_name_or_read_a_class() {
        assert!(adapt_html(&[]).is_err());
        assert!(adapt_html(&["<html><body></body></html>"]).is_err());
        let no_article = r#"<a class="headerlink" href="classes/Demo-Lib-X.html#toc">x</a>"#;
        assert!(adapt_html(&[no_article]).is_err());
    }
}
