//! Adapter for the `java-api/1` JSON emitted by `languages/java/code/extractor/JsonDoclet.java`, and for the HTML
//! that `javadoc -d` writes ([`adapt_html`]). Both build the same symbols; the HTML input notes what
//! it cannot give in `ext["html_omits"]`.
//!
//! Decisions:
//! - Ids are built from names only: types use the qualified name (`com.x.Outer.Inner`), members
//!   use `Type#name(erasedParamTypes)`, fields/constants/enum constants/record components use
//!   `Type#name`. Generics are stripped from the parameter list so a generic-only change does not
//!   change identity.
//! - Nested types arrive as separate entries; `parent` is the enclosing type (qualified name minus
//!   its last segment) when `nesting` is `MEMBER`.
//! - Visibility is taken from the modifiers: `public`/`protected`/`private` map directly and a
//!   member with no visibility word (package-private) maps to `Internal`. Visibility words are removed from
//!   `modifiers`.
//! - Records map to `Kind::Class` with `ext.java_kind = "record"`; record components map to
//!   `Kind::Property` with `ext.record_component = true`. Enum constants carry `ext.ordinal`.
//! - Implicit supertypes (`Object`, `Enum`, `Record`) are not reported; `permits` goes to `ext`.
//!   A sole `java.lang.Object` type-parameter bound is dropped as implicit.
//! - `static final` fields with a constant value become `Kind::Constant` with `value`.
//! - Annotation element defaults are stored in `value`.
//! - `deprecated` is built from the flag, `@Deprecated(since, forRemoval)` and the `@deprecated`
//!   doc tag (message). `internal` is set for an `@...Internal` annotation or an `@hidden` /
//!   `@internal` doc tag.
//! - Parameter annotations have no slot and go to `ext.param_annotations`; `@Nullable` sets
//!   `TypeRef.nullable`, primitives are non-nullable.
//! - Type origin: a type variable in scope (declared by the symbol, an enclosing type, or the
//!   enclosing method) is `TypeParam` with no `target`; primitives and `java.*`/`jdk.*` are Builtin;
//!   names in the dump are Internal (with `target`); qualified names under the analysed package
//!   that the dump does not list are Internal without `target` (the dump may be a subset); other
//!   qualified names are External; bare names that are not in scope stay Unknown.
//! - Inherited members are NOT flattened (the tool lists declared members only and most supertypes
//!   are external); each type with a non-JDK external supertype is recorded in `unresolved`.
//! - `package` is the longest common package prefix of the top-level types.
use crate::model::*;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Doc {
    format: String,
    #[serde(default)]
    types: Vec<JType>,
}

#[derive(Deserialize, Default)]
struct JTypeParam {
    name: String,
    #[serde(default)]
    bounds: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct JType {
    kind: String,
    qualified_name: String,
    #[serde(default)]
    nesting: String,
    #[serde(default)]
    modifiers: Vec<String>,
    #[serde(default)]
    annotations: Vec<String>,
    #[serde(default)]
    deprecated: bool,
    doc: Option<String>,
    #[serde(default)]
    type_parameters: Vec<JTypeParam>,
    superclass: Option<String>,
    #[serde(default)]
    interfaces: Vec<String>,
    #[serde(default)]
    permits: Vec<String>,
    #[serde(default)]
    members: Vec<JMember>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct JParam {
    name: String,
    #[serde(rename = "type")]
    ty: String,
    #[serde(default)]
    annotations: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct JMember {
    kind: String,
    name: String,
    #[serde(default)]
    modifiers: Vec<String>,
    #[serde(default)]
    annotations: Vec<String>,
    #[serde(default)]
    deprecated: bool,
    doc: Option<String>,
    #[serde(default)]
    type_parameters: Vec<JTypeParam>,
    return_type: Option<String>,
    #[serde(default)]
    var_args: bool,
    default_value: Option<String>,
    #[serde(default)]
    parameters: Vec<JParam>,
    #[serde(default)]
    throws: Vec<String>,
    #[serde(rename = "type")]
    ty: Option<String>,
    constant_value: Option<String>,
}

#[derive(Clone)]
struct Ctx {
    /// Qualified names of every type in the dump.
    types: BTreeSet<String>,
    /// Root namespace of the analysed package; qualified names under it are Internal.
    package: String,
    /// Type parameter names declared by each type in the dump, keyed by qualified name.
    decl: BTreeMap<String, Vec<String>>,
    /// Type parameter names in scope at the current position.
    vars: Vec<String>,
}

const PRIMS: &[&str] = &[
    "int", "long", "short", "byte", "char", "boolean", "float", "double", "void",
];

/// Convert the raw java tool output (the JsonDoclet dump) into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let doc: Doc = serde_json::from_str(input).context("invalid java api json")?;
    if !doc.format.starts_with("java-api/") {
        bail!("unsupported java api format {:?}", doc.format);
    }
    let source = SourceInfo {
        tool: "javadoc-json-doclet".into(),
        tool_version: None,
        format_version: doc.format.strip_prefix("java-api/").map(str::to_string),
    };
    adapt_types(&doc.types, source)
}

/// Builds the snapshot from the class records, whichever input they were read from.
fn adapt_types(types: &[JType], source: SourceInfo) -> Result<Snapshot> {
    let root = Ctx {
        types: types.iter().map(|t| t.qualified_name.clone()).collect(),
        package: common_package(types),
        decl: types
            .iter()
            .map(|t| {
                let vars = t.type_parameters.iter().map(|p| p.name.clone()).collect();
                (t.qualified_name.clone(), vars)
            })
            .collect(),
        vars: vec![],
    };
    let mut symbols = Vec::new();
    let mut unresolved = Vec::new();
    for t in types {
        adapt_type(t, &root, &mut symbols, &mut unresolved);
    }
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "java".into(),
        package: root.package,
        source,
        symbols,
        unresolved,
    })
}

fn package_of(qn: &str) -> String {
    qn.split('.')
        .take_while(|s| !s.chars().next().is_some_and(char::is_uppercase))
        .collect::<Vec<_>>()
        .join(".")
}

fn common_package(types: &[JType]) -> String {
    let mut common: Option<Vec<String>> = None;
    for t in types.iter().filter(|t| t.nesting != "MEMBER") {
        let p: Vec<String> = package_of(&t.qualified_name)
            .split('.')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        common = Some(match common {
            None => p,
            Some(c) => c
                .iter()
                .zip(&p)
                .take_while(|(a, b)| a == b)
                .map(|(a, _)| a.clone())
                .collect(),
        });
    }
    common.unwrap_or_default().join(".")
}

fn split_vis(mods: &[String]) -> (Visibility, Vec<String>) {
    let vis = if mods.iter().any(|m| m == "public") {
        Visibility::Public
    } else if mods.iter().any(|m| m == "protected") {
        Visibility::Protected
    } else if mods.iter().any(|m| m == "private") {
        Visibility::Private
    } else {
        Visibility::Internal
    };
    let rest = mods
        .iter()
        .filter(|m| !matches!(m.as_str(), "public" | "protected" | "private"))
        .cloned()
        .collect();
    (vis, rest)
}

fn doc_tag(doc: &str, tag: &str) -> Option<String> {
    let mut out: Option<String> = None;
    for line in doc.lines() {
        let l = line.trim();
        match (&mut out, l.strip_prefix(tag)) {
            (None, Some(rest)) => out = Some(rest.trim().to_string()),
            (Some(_), _) if l.starts_with('@') => break,
            (Some(s), _) if !l.is_empty() => {
                s.push(' ');
                s.push_str(l);
            }
            _ => {}
        }
    }
    out
}

fn annotation_arg(anno: &str, key: &str) -> Option<String> {
    let i = anno.find(&format!("{key}="))? + key.len() + 1;
    let rest = &anno[i..];
    let end = rest.find([',', ')']).unwrap_or(rest.len());
    Some(rest[..end].trim().trim_matches('"').to_string())
}

fn deprecation(flag: bool, annos: &[String], doc: &Option<String>) -> Option<Deprecation> {
    let anno = annos
        .iter()
        .find(|a| a.starts_with("@java.lang.Deprecated"));
    if !flag && anno.is_none() {
        return None;
    }
    Some(Deprecation {
        message: doc
            .as_deref()
            .and_then(|d| doc_tag(d, "@deprecated"))
            .filter(|s| !s.is_empty()),
        since: anno.and_then(|a| annotation_arg(a, "since")),
        for_removal: anno
            .and_then(|a| annotation_arg(a, "forRemoval"))
            .is_some_and(|v| v == "true"),
    })
}

fn is_internal(annos: &[String], doc: &Option<String>) -> bool {
    annos.iter().any(|a| {
        let name = a.split('(').next().unwrap_or("");
        name.ends_with(".Internal") || name.ends_with("Internal")
    }) || doc.as_deref().is_some_and(|d| {
        d.lines()
            .any(|l| matches!(l.trim(), "@hidden" | "@internal"))
    })
}

fn split_top(s: &str) -> Vec<&str> {
    let (mut depth, mut start, mut out) = (0i32, 0, vec![]);
    for (i, c) in s.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[start..].trim());
    out
}

fn erase(s: &str) -> String {
    let (mut depth, mut out) = (0i32, String::new());
    for c in s.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            c if depth == 0 && !c.is_whitespace() => out.push(c),
            _ => {}
        }
    }
    out
}

fn parse_type(raw: &str, cx: &Ctx, nullable: bool) -> TypeRef {
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut t = parse_inner(&text, cx);
    let base = text.trim_end_matches("[]");
    if nullable {
        t.nullable = Some(true);
    } else if PRIMS.contains(&base) && base != "void" && base == text {
        t.nullable = Some(false);
    }
    t
}

fn parse_inner(text: &str, cx: &Ctx) -> TypeRef {
    let mut t = TypeRef::text(text);
    if let Some(elem) = text.strip_suffix("[]") {
        let e = parse_inner(elem, cx);
        t.origin = e.origin;
        t.target = e.target;
        t.args = e.args;
        return t;
    }
    if text.starts_with('?') {
        if let Some(b) = text
            .split_once(" extends ")
            .or_else(|| text.split_once(" super "))
        {
            let a = parse_inner(b.1, cx);
            t.origin = a.origin;
            t.args = vec![a];
        }
        return t;
    }
    let (base, args) = match text.find('<') {
        Some(i) if text.ends_with('>') => {
            let args = split_top(&text[i + 1..text.len() - 1]);
            (
                &text[..i],
                args.into_iter().map(|a| parse_inner(a, cx)).collect(),
            )
        }
        Some(_) => (text, vec![]),
        None => (text, vec![]),
    };
    t.args = args;
    let own_package = !cx.package.is_empty() && base.starts_with(&format!("{}.", cx.package));
    if cx.vars.iter().any(|v| v == base) {
        t.origin = Origin::TypeParam;
    } else if PRIMS.contains(&base) || base.starts_with("java.") || base.starts_with("jdk.") {
        t.origin = Origin::Builtin;
    } else if cx.types.contains(base) {
        t.origin = Origin::Internal;
        t.target = Some(base.to_string());
    } else if own_package {
        t.origin = Origin::Internal;
    } else if base.contains('.') {
        t.origin = Origin::External;
    }
    t
}

fn type_params(ps: &[JTypeParam], cx: &Ctx) -> Vec<TypeParam> {
    ps.iter()
        .map(|p| TypeParam {
            name: p.name.clone(),
            bounds: p
                .bounds
                .iter()
                .filter(|b| b.as_str() != "java.lang.Object")
                .map(|b| parse_type(b, cx, false))
                .collect(),
            variance: None,
            default: None,
        })
        .collect()
}

fn has_nullable(annos: &[String]) -> bool {
    annos
        .iter()
        .any(|a| a.split('(').next().unwrap_or("").ends_with("Nullable"))
}

/// Type parameters in scope for a type: its own and those of every enclosing type in the dump.
fn scope_vars(qn: &str, decl: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = qn;
    loop {
        if let Some(vars) = decl.get(rest) {
            out.extend(vars.iter().cloned());
        }
        match rest.rsplit_once('.') {
            Some((outer, _)) => rest = outer,
            None => break,
        }
    }
    out
}

fn adapt_type(t: &JType, root: &Ctx, out: &mut Vec<Symbol>, unresolved: &mut Vec<Unresolved>) {
    let id = t.qualified_name.clone();
    let name = id.rsplit('.').next().unwrap_or(&id).to_string();
    let kind = match t.kind.as_str() {
        "ENUM" => Kind::Enum,
        "INTERFACE" => Kind::Interface,
        "ANNOTATION_TYPE" => Kind::Annotation,
        "CLASS" | "RECORD" => Kind::Class,
        _ => {
            unresolved.push(Unresolved {
                symbol: Some(id.clone()),
                reason: format!("unknown type kind {}", t.kind),
            });
            Kind::Other
        }
    };
    let mut cx = Ctx {
        vars: scope_vars(&id, &root.decl),
        ..root.clone()
    };
    let mut s = Symbol::new(id.clone(), kind, name);
    if t.nesting == "MEMBER" {
        s.parent = id
            .rsplit_once('.')
            .map(|(p, _)| p.to_string())
            .filter(|p| cx.types.contains(p));
    }
    let (vis, mods) = split_vis(&t.modifiers);
    s.visibility = vis;
    s.modifiers = mods;
    s.type_params = type_params(&t.type_parameters, &cx);
    let rel = if kind == Kind::Interface {
        "extends"
    } else {
        "implements"
    };
    let implicit = |sc: &str| {
        sc == "java.lang.Object" || sc == "java.lang.Record" || sc.starts_with("java.lang.Enum<")
    };
    if let Some(sc) = t.superclass.as_deref().filter(|sc| !implicit(sc)) {
        s.supertypes.push(Supertype {
            relation: "extends".into(),
            ty: parse_type(sc, &cx, false),
        });
    }
    for i in &t.interfaces {
        s.supertypes.push(Supertype {
            relation: rel.into(),
            ty: parse_type(i, &cx, false),
        });
    }
    for st in &s.supertypes {
        if st.ty.origin == Origin::External {
            unresolved.push(Unresolved {
                symbol: Some(id.clone()),
                reason: format!(
                    "inherited members from external supertype {} are not listed",
                    st.ty.text
                ),
            });
        }
    }
    s.deprecated = deprecation(t.deprecated, &t.annotations, &t.doc);
    s.internal = is_internal(&t.annotations, &t.doc);
    s.docs = t.doc.clone();
    s.annotations = t.annotations.clone();
    s.ext
        .insert("java_kind".into(), json!(t.kind.to_lowercase()));
    s.ext.insert("kind".into(), json!(t.kind));
    s.ext.insert("nesting".into(), json!(t.nesting));
    s.ext.insert("modifiers".into(), json!(t.modifiers));
    if let Some(sc) = &t.superclass {
        s.ext.insert("superclass".into(), json!(sc));
    }
    if !t.permits.is_empty() {
        s.ext.insert("permits".into(), json!(t.permits));
    }
    out.push(s);

    let mut ordinal = 0;
    for m in &t.members {
        let ord = if m.kind == "ENUM_CONSTANT" {
            ordinal += 1;
            Some(ordinal - 1)
        } else {
            None
        };
        if let Some(sym) = adapt_member(m, &id, &mut cx, ord, unresolved) {
            out.push(sym);
        }
    }
}

fn adapt_member(
    m: &JMember,
    parent: &str,
    cx: &mut Ctx,
    ordinal: Option<usize>,
    unresolved: &mut Vec<Unresolved>,
) -> Option<Symbol> {
    let (vis, mods) = split_vis(&m.modifiers);
    let outer_vars = cx.vars.clone();
    cx.vars
        .extend(m.type_parameters.iter().map(|p| p.name.clone()));
    let nul = has_nullable(&m.annotations);
    let mut s;
    match m.kind.as_str() {
        "METHOD" | "CONSTRUCTOR" => {
            let is_ctor = m.kind == "CONSTRUCTOR";
            let params: Vec<String> = m.parameters.iter().map(|p| erase(&p.ty)).collect();
            let id = format!("{parent}#{}({})", m.name, params.join(","));
            let kind = if is_ctor {
                Kind::Constructor
            } else {
                Kind::Method
            };
            let name = if is_ctor {
                parent.rsplit('.').next().unwrap_or(parent).to_string()
            } else {
                m.name.clone()
            };
            s = Symbol::new(id, kind, name);
            let n = m.parameters.len();
            let mut pann = serde_json::Map::new();
            let ps = m
                .parameters
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    if !p.annotations.is_empty() {
                        pann.insert(p.name.clone(), json!(p.annotations));
                    }
                    let variadic = m.var_args && i + 1 == n;
                    Param {
                        name: p.name.clone(),
                        kind: if variadic {
                            ParamKind::Variadic
                        } else {
                            ParamKind::Positional
                        },
                        ty: Some(parse_type(&p.ty, cx, has_nullable(&p.annotations))),
                        optional: variadic,
                        default: None,
                    }
                })
                .collect();
            if !pann.is_empty() {
                s.ext
                    .insert("param_annotations".into(), Value::Object(pann));
            }
            s.signature = Some(Signature {
                params: ps,
                returns: if is_ctor {
                    None
                } else {
                    m.return_type.as_deref().map(|r| parse_type(r, cx, nul))
                },
                throws: m.throws.iter().map(|t| parse_type(t, cx, false)).collect(),
            });
            s.type_params = type_params(&m.type_parameters, cx);
            s.value = m.default_value.clone();
        }
        "FIELD" | "ENUM_CONSTANT" | "RECORD_COMPONENT" => {
            let id = format!("{parent}#{}", m.name);
            let kind = match m.kind.as_str() {
                "ENUM_CONSTANT" => Kind::EnumCase,
                "RECORD_COMPONENT" => Kind::Property,
                _ if m.constant_value.is_some()
                    && mods.iter().any(|x| x == "static")
                    && mods.iter().any(|x| x == "final") =>
                {
                    Kind::Constant
                }
                _ => Kind::Field,
            };
            s = Symbol::new(id, kind, m.name.clone());
            s.ty = m.ty.as_deref().map(|t| parse_type(t, cx, nul));
            s.value = m.constant_value.clone();
            if m.kind == "RECORD_COMPONENT" {
                s.ext.insert("record_component".into(), json!(true));
            }
            if let Some(o) = ordinal {
                s.ext.insert("ordinal".into(), json!(o));
            }
        }
        other => {
            unresolved.push(Unresolved {
                symbol: Some(format!("{parent}#{}", m.name)),
                reason: format!("unknown member kind {other}"),
            });
            cx.vars = outer_vars;
            return None;
        }
    }
    cx.vars = outer_vars;
    s.parent = Some(parent.to_string());
    s.ext.insert("kind".into(), json!(m.kind));
    s.ext.insert("modifiers".into(), json!(m.modifiers));
    if let Some(r) = &m.return_type {
        s.ext.insert("returnType".into(), json!(r));
    }
    if m.var_args {
        s.ext.insert("varArgs".into(), json!(true));
    }
    s.visibility = vis;
    s.modifiers = mods;
    s.deprecated = deprecation(m.deprecated, &m.annotations, &m.doc);
    s.internal = is_internal(&m.annotations, &m.doc);
    s.docs = m.doc.clone();
    s.annotations = m.annotations.clone();
    Some(s)
}

/// Converts the HTML `javadoc -d` writes (one page per class, interface, enum, record and
/// annotation type, plus `constant-values.html`) into the same class records the JSON dump gives,
/// so every rule above applies to both inputs. Pages that are not class pages (package, index,
/// search) are skipped. Decisions, beyond the ones above:
/// - Qualified names come from the page: the package from the `description` meta tag, the name from
///   the heading. A type link is qualified from its `title` (the package) and the file name it points
///   at (`Map.Entry.html`), so `Map<String, Entry>` reads as the JSON dump's `java.util.Map<...>`.
///   Anchors inside a page (member and type-parameter links) keep their text.
/// - Implicit modifiers that javadoc does not print are added where javac's dump has them: an
///   interface's methods are `public` (and `abstract` unless default, static or private), its
///   fields `public static final`, annotation elements `public abstract`, enum constants
///   `public static final`, record components `public`, a nested non-class type `static`, an
///   interface or annotation `abstract` and a record `final`. The sealed flag of an enum with
///   constant bodies is not shown, so it is not set.
/// - Implicit supertypes match the dump: `java.lang.Object`, `java.lang.Enum<T>`, `java.lang.Record`
///   and `java.lang.annotation.Annotation`.
/// - Constant values come from `constant-values.html` when it is among the inputs, with the
///   literal's javadoc spelling undone (`"x"` to `x`, `10L` to `10`). Without that page a static
///   final field is a plain field, and `html_omits` says so.
/// - Docs are the rendered text: the description, `@deprecated` from the deprecation comment, and
///   `@param`, `@return`, `@throws`, `@since` and annotation `Default:` values from the notes. Tags
///   javadoc does not render are not recovered.
/// - Annotations are the ones javadoc prints in the signature (documented annotation types), and
///   parameter annotations are not printed, so they are missing.
/// - Every symbol carries `ext["html_omits"]`, the things this input cannot give for it:
///   `internal_tags` (`@hidden` and `@internal` are not rendered), `undocumented_annotations`,
///   `param_annotations` (methods with parameters), `enum_sealed`, `constant_values` (a static
///   final field and no `constant-values.html` in the input) and `unlinked_type` (a type printed by
///   its simple name because javadoc did not link it, so its package is unknown).
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let (types, has_constants) = html::read(pages)?;
    let source = SourceInfo {
        tool: "javadoc-html".into(),
        tool_version: None,
        format_version: None,
    };
    let mut snap = adapt_types(&types, source)?;
    for s in &mut snap.symbols {
        let omits = html::omits(s, has_constants);
        s.ext.insert("html_omits".into(), json!(omits));
    }
    Ok(snap)
}

/// The reader for the pages `javadoc -d` writes. Class pages are recognised by their type signature.
mod html {
    use super::*;
    use scraper::{ElementRef, Html, Selector};

    fn sel(s: &str) -> Selector {
        Selector::parse(s).expect("static selector")
    }

    fn has_class(e: &ElementRef, c: &str) -> bool {
        e.value()
            .attr("class")
            .is_some_and(|v| v.split_whitespace().any(|x| x == c))
    }

    /// Collapses whitespace, including the `&nbsp;` javadoc puts between a type and a name.
    fn norm(s: &str) -> String {
        s.replace('\u{a0}', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn text_of(e: ElementRef) -> String {
        norm(&e.text().collect::<String>())
    }

    fn words(s: &str) -> Vec<String> {
        norm(s)
            .split(' ')
            .filter(|w| !w.is_empty())
            .map(String::from)
            .collect()
    }

    /// A type as the JSON dump writes it: spaces after commas inside `<...>` are dropped.
    fn ty_text(s: &str) -> String {
        norm(s).replace(", ", ",")
    }

    /// The text of `e` with each type link replaced by its qualified name.
    fn qtext(e: ElementRef) -> String {
        let mut out = String::new();
        for child in e.children() {
            if let Some(t) = child.value().as_text() {
                out.push_str(t);
            } else if let Some(c) = ElementRef::wrap(child) {
                if c.value().name() == "a" {
                    out.push_str(&link_name(c));
                } else {
                    out.push_str(&qtext(c));
                }
            }
        }
        out
    }

    /// The qualified name a link stands for, from its `title` ("class or interface in java.lang")
    /// and the file it points at. Anchors (members, type parameters) and unknown links keep their text.
    fn link_name(a: ElementRef) -> String {
        let shown = text_of(a);
        let href = a.value().attr("href").unwrap_or("");
        let title = a.value().attr("title").unwrap_or("");
        if href.is_empty() || href.contains('#') {
            return shown;
        }
        let file = href.rsplit('/').next().unwrap_or(href);
        let Some(stem) = file.strip_suffix(".html") else {
            return shown;
        };
        let at = if shown.starts_with('@') { "@" } else { "" };
        match title.rsplit_once(" in ").map(|(_, p)| p.trim()) {
            Some(pkg) if !pkg.is_empty() => format!("{at}{pkg}.{stem}"),
            _ => shown,
        }
    }

    /// Splits at `sep` outside `<>`, `()`, `[]`, `{}` and string literals; empty parts are dropped.
    fn split_outside(s: &str, sep: char) -> Vec<String> {
        let (mut depth, mut quoted, mut start, mut out) = (0i32, false, 0usize, Vec::new());
        for (i, c) in s.char_indices() {
            match c {
                '"' => quoted = !quoted,
                _ if quoted => {}
                '<' | '(' | '[' | '{' => depth += 1,
                '>' | ')' | ']' | '}' => depth -= 1,
                c if c == sep && depth == 0 => {
                    out.push(s[start..i].trim().to_string());
                    start = i + c.len_utf8();
                }
                _ => {}
            }
        }
        out.push(s[start..].trim().to_string());
        out.retain(|p| !p.is_empty());
        out
    }

    /// The end (exclusive) of the annotation that starts `s`, with its argument list if any.
    fn annotation_end(s: &str) -> usize {
        let b = s.as_bytes();
        let mut i = 1;
        while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'.' | b'_' | b'$')) {
            i += 1;
        }
        if i < b.len() && b[i] == b'(' {
            let (mut depth, mut quoted) = (0i32, false);
            while i < b.len() {
                let c = b[i];
                if quoted {
                    if c == b'\\' {
                        i += 1;
                    } else if c == b'"' {
                        quoted = false;
                    }
                } else if c == b'"' {
                    quoted = true;
                } else if c == b'(' {
                    depth += 1;
                } else if c == b')' {
                    depth -= 1;
                    if depth == 0 {
                        return i + 1;
                    }
                }
                i += 1;
            }
        }
        i.min(s.len())
    }

    fn split_annotations(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = s.trim();
        while rest.starts_with('@') {
            let end = annotation_end(rest);
            out.push(rest[..end].to_string());
            rest = rest[end..].trim_start();
        }
        out
    }

    /// Parameters from the text inside the parentheses: `@A T name` or `T... name`.
    pub(super) fn parse_params(inner: &str) -> (Vec<JParam>, bool) {
        let mut params = Vec::new();
        let mut variadic = false;
        for part in split_outside(inner, ',') {
            let mut rest = part.as_str();
            let mut annotations = Vec::new();
            while rest.starts_with('@') {
                let end = annotation_end(rest);
                annotations.push(rest[..end].to_string());
                rest = rest[end..].trim_start();
            }
            let rest = rest.strip_prefix("final ").unwrap_or(rest);
            let Some((ty, name)) = rest.rsplit_once(' ') else {
                continue;
            };
            let mut ty = ty_text(ty);
            if let Some(elem) = ty.strip_suffix("...") {
                ty = format!("{elem}[]");
                variadic = true;
            }
            params.push(JParam {
                name: name.to_string(),
                ty,
                annotations,
            });
        }
        (params, variadic)
    }

    /// Type parameters from `T extends A & B, U` (the text inside the angle brackets).
    fn parse_type_params(inner: &str) -> Vec<JTypeParam> {
        split_outside(inner, ',')
            .into_iter()
            .map(|p| {
                let (name, bounds) = match p.split_once(" extends ") {
                    Some((n, b)) => (n.trim().to_string(), split_outside(b, '&')),
                    None => (p.clone(), Vec::new()),
                };
                JTypeParam {
                    name,
                    bounds: bounds.iter().map(|b| ty_text(b)).collect(),
                }
            })
            .collect()
    }

    /// The type parameters inside the first `<...>` of a name such as `Shapes<T extends X>`.
    fn name_type_params(name: &str) -> Vec<JTypeParam> {
        match (name.find('<'), name.rfind('>')) {
            (Some(a), Some(b)) if b > a => parse_type_params(&name[a + 1..b]),
            _ => Vec::new(),
        }
    }

    /// The text between a `(` and its matching `)`, for a string that starts with `(`.
    fn balanced(s: &str) -> Option<&str> {
        let mut depth = 0i32;
        for (i, c) in s.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(&s[1..i]);
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// Constant values from `constant-values.html`: the id (`pkg.Type.NAME`) to the declared type
    /// and the value as written.
    fn constants(doc: &Html, out: &mut BTreeMap<String, (String, String)>) {
        for table in doc.select(&sel("div.summary-table")) {
            let cells: Vec<ElementRef> = table
                .children()
                .filter_map(ElementRef::wrap)
                .filter(|c| !has_class(c, "table-header"))
                .collect();
            for row in cells.chunks(3) {
                let [first, _, last] = row else {
                    continue;
                };
                let Some(code) = first.select(&sel("code[id]")).next() else {
                    continue;
                };
                let id = code.value().attr("id").unwrap_or_default().to_string();
                let ty = text_of(*first)
                    .split(' ')
                    .next_back()
                    .unwrap_or_default()
                    .to_string();
                out.insert(id, (ty, text_of(*last)));
            }
        }
    }

    /// The constant as the JSON dump spells it (`String.valueOf`), undoing the source literal.
    pub(super) fn constant_literal(ty: &str, raw: &str) -> String {
        match ty {
            "String" if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') => raw
                [1..raw.len() - 1]
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\\"", "\"")
                .replace("\\\\", "\\"),
            "long" => raw.strip_suffix(['L', 'l']).unwrap_or(raw).to_string(),
            "float" => raw.strip_suffix(['f', 'F']).unwrap_or(raw).to_string(),
            "char" if raw.len() == 3 && raw.starts_with('\'') && raw.ends_with('\'') => {
                raw[1..2].to_string()
            }
            _ => raw.to_string(),
        }
    }

    /// The package from the `description` meta tag ("declaration: package: demo, class: X").
    fn package_of(doc: &Html) -> String {
        doc.select(&sel("meta[name=description]"))
            .next()
            .and_then(|m| m.value().attr("content"))
            .and_then(|c| c.split_once("package: ").map(|(_, r)| r))
            .and_then(|r| r.split(',').next())
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty() && p != "unnamed package")
            .unwrap_or_default()
    }

    fn kind_of(title: &str) -> &'static str {
        if title.starts_with("Annotation") {
            "ANNOTATION_TYPE"
        } else if title.starts_with("Enum") {
            "ENUM"
        } else if title.starts_with("Record") {
            "RECORD"
        } else if title.starts_with("Interface") {
            "INTERFACE"
        } else {
            "CLASS"
        }
    }

    /// Text of a block with the paragraphs kept apart.
    fn block_text(e: ElementRef) -> String {
        let mut out = String::new();
        for n in e.descendants() {
            if let Some(t) = n.value().as_text() {
                out.push_str(t);
            } else if let Some(el) = n.value().as_element() {
                if matches!(el.name(), "p" | "br" | "li" | "pre" | "div" | "dd" | "dt") {
                    out.push('\n');
                }
            }
        }
        out.split('\n')
            .map(norm)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// What a declaration's own section says: deprecation, description and notes.
    struct Docs {
        deprecated: bool,
        message: Option<String>,
        text: Option<String>,
        notes: Vec<String>,
        default: Option<String>,
    }

    fn docs_of(scope: ElementRef) -> Docs {
        let mut docs = Docs {
            deprecated: false,
            message: None,
            text: None,
            notes: Vec::new(),
            default: None,
        };
        // Members put the deprecation in `div.deprecation-block`, types and summaries in `div.block`.
        for block in scope.select(&sel("div.block, div.deprecation-block")) {
            match block.select(&sel("span.deprecated-label")).next() {
                Some(label) => {
                    docs.deprecated = true;
                    let whole = norm(&block_text(block));
                    let label = text_of(label);
                    let msg = whole.strip_prefix(label.as_str()).unwrap_or(&whole);
                    docs.message = Some(msg.trim().to_string());
                }
                None if docs.text.is_none() => docs.text = Some(block_text(block)),
                None => {}
            }
        }
        for dl in scope.select(&sel("dl.notes")) {
            let mut label = String::new();
            for child in dl.children().filter_map(ElementRef::wrap) {
                match child.value().name() {
                    "dt" => label = text_of(child),
                    "dd" => {
                        let body = ty_text(&qtext(child));
                        let (name, desc) = match body.split_once(" - ") {
                            Some((n, d)) => (n.to_string(), d.to_string()),
                            None => (body.clone(), String::new()),
                        };
                        let line = match label.as_str() {
                            "Parameters:" => format!("@param {name} {desc}"),
                            "Type Parameters:" => format!("@param <{name}> {desc}"),
                            "Throws:" => format!("@throws {name} {desc}"),
                            "Returns:" => format!("@return {body}"),
                            "Since:" => format!("@since {body}"),
                            "Default:" => {
                                docs.default = Some(norm(&qtext(child)));
                                continue;
                            }
                            _ => continue,
                        };
                        docs.notes.push(line.trim_end().to_string());
                    }
                    _ => {}
                }
            }
        }
        docs
    }

    /// The docs as the raw comment would show them, for the rules that read tags.
    fn doc_comment(docs: &Docs) -> Option<String> {
        let mut lines = Vec::new();
        if let Some(t) = &docs.text {
            lines.push(t.clone());
        }
        if let Some(m) = &docs.message {
            lines.push(if m.is_empty() {
                "@deprecated".to_string()
            } else {
                format!("@deprecated {m}")
            });
        }
        lines.extend(docs.notes.iter().cloned());
        (!lines.is_empty()).then(|| lines.join("\n"))
    }

    fn add_missing(mods: &mut Vec<String>, wanted: &[&str]) {
        for w in wanted {
            if !mods.iter().any(|m| m == w) {
                mods.push(w.to_string());
            }
        }
    }

    const MODIFIER_ORDER: &[&str] = &[
        "public",
        "protected",
        "private",
        "abstract",
        "default",
        "static",
        "sealed",
        "non-sealed",
        "final",
        "transient",
        "volatile",
        "synchronized",
        "native",
        "strictfp",
    ];

    fn ordered(mut mods: Vec<String>) -> Vec<String> {
        mods.sort_by_key(|m| {
            MODIFIER_ORDER
                .iter()
                .position(|o| o == m)
                .unwrap_or(usize::MAX)
        });
        mods.dedup();
        mods
    }

    /// The supertypes of a type, from its `extends`/`implements`/`permits` text.
    fn heritage(text: &str, kind: &str, qn: &str) -> (Option<String>, Vec<String>, Vec<String>) {
        let (rest, permits) = match text.split_once(" permits ") {
            Some((a, b)) => (a, split_outside(b, ',')),
            None => (text, Vec::new()),
        };
        let body = rest.trim();
        let (ext, imp) = match body.strip_prefix("extends ") {
            Some(b) => match b.split_once(" implements ") {
                Some((e, i)) => (e, i),
                None => (b, ""),
            },
            None => ("", body.strip_prefix("implements ").unwrap_or("")),
        };
        let ext: Vec<String> = split_outside(ext, ',').iter().map(|t| ty_text(t)).collect();
        let imp: Vec<String> = split_outside(imp, ',').iter().map(|t| ty_text(t)).collect();
        let permits = permits.iter().map(|t| ty_text(t)).collect();
        match kind {
            "INTERFACE" => (None, ext, permits),
            "ANNOTATION_TYPE" => (
                None,
                vec!["java.lang.annotation.Annotation".into()],
                permits,
            ),
            "ENUM" => (Some(format!("java.lang.Enum<{qn}>")), imp, permits),
            "RECORD" => (Some("java.lang.Record".into()), imp, permits),
            _ => (
                Some(
                    ext.first()
                        .cloned()
                        .unwrap_or_else(|| "java.lang.Object".into()),
                ),
                imp,
                permits,
            ),
        }
    }

    /// The record components, from the parenthesised list after the name in the signature.
    fn record_components(sig: ElementRef, name: ElementRef) -> Vec<JMember> {
        let whole = norm(&qtext(sig));
        let name = norm(&qtext(name));
        let Some(at) = whole.find(&name) else {
            return Vec::new();
        };
        let rest = whole[at + name.len()..].trim_start();
        let Some(inner) = balanced(rest) else {
            return Vec::new();
        };
        parse_params(inner)
            .0
            .into_iter()
            .map(|p| JMember {
                kind: "RECORD_COMPONENT".into(),
                name: p.name,
                modifiers: vec!["public".into()],
                ty: Some(p.ty),
                ..Default::default()
            })
            .collect()
    }

    /// The kind of a member from the section its detail sits in.
    fn detail_kind(detail: ElementRef) -> Option<&'static str> {
        let mut cur = detail.parent();
        while let Some(n) = cur {
            if let Some(e) = ElementRef::wrap(n) {
                if e.value().name() == "section" {
                    let class = e.value().attr("class").unwrap_or("");
                    let has = |c: &str| class.split_whitespace().any(|x| x == c);
                    return if has("constructor-details") {
                        Some("CONSTRUCTOR")
                    } else if has("method-details") || has("member-details") {
                        Some("METHOD")
                    } else if has("field-details") {
                        Some("FIELD")
                    } else if has("constant-details") {
                        Some("ENUM_CONSTANT")
                    } else {
                        None
                    };
                }
            }
            cur = n.parent();
        }
        None
    }

    /// One declared member, from its `section.detail`. The owner decides implicit modifiers.
    fn member(
        detail: ElementRef,
        kind: &str,
        owner: (&str, &str),
        consts: &BTreeMap<String, (String, String)>,
    ) -> Option<JMember> {
        let sig = detail.select(&sel("div.member-signature")).next()?;
        let part = |c: &str| sig.select(&sel(c)).next();
        let name = part("span.element-name").map(text_of).unwrap_or_default();
        let mut modifiers = part("span.modifiers")
            .map(|m| words(&text_of(m)))
            .unwrap_or_default();
        let annotations = part("span.annotations")
            .map(|a| split_annotations(&norm(&qtext(a))))
            .unwrap_or_default();
        let type_parameters = part("span.type-parameters")
            .map(|t| name_type_params(&norm(&qtext(t))))
            .unwrap_or_default();
        let ret = part("span.return-type").map(|r| ty_text(&qtext(r)));
        let (parameters, var_args) = part("span.parameters")
            .map(|p| {
                let t = norm(&qtext(p));
                let inner = t
                    .strip_prefix('(')
                    .and_then(|x| x.strip_suffix(')'))
                    .unwrap_or(t.as_str());
                parse_params(inner)
            })
            .unwrap_or_default();
        let throws = part("span.exceptions")
            .map(|x| {
                split_outside(&norm(&qtext(x)), ',')
                    .iter()
                    .map(|t| ty_text(t))
                    .collect()
            })
            .unwrap_or_default();
        let docs = docs_of(detail);
        let (owner_kind, owner_qn) = owner;
        let interface = matches!(owner_kind, "INTERFACE" | "ANNOTATION_TYPE");
        match kind {
            "METHOD" if interface => {
                if !modifiers
                    .iter()
                    .any(|m| matches!(m.as_str(), "private" | "protected"))
                {
                    add_missing(&mut modifiers, &["public"]);
                }
                if !modifiers
                    .iter()
                    .any(|m| matches!(m.as_str(), "default" | "static" | "private"))
                {
                    add_missing(&mut modifiers, &["abstract"]);
                }
            }
            "FIELD" if interface => add_missing(&mut modifiers, &["public", "static", "final"]),
            "ENUM_CONSTANT" => add_missing(&mut modifiers, &["public", "static", "final"]),
            _ => {}
        }
        let constant_value = if kind == "FIELD" {
            consts
                .get(&format!("{owner_qn}.{name}"))
                .map(|(ty, raw)| constant_literal(ty, raw))
        } else {
            None
        };
        let (name, return_type, ty) = match kind {
            "CONSTRUCTOR" => ("<init>".to_string(), Some("void".to_string()), None),
            "METHOD" => (name, ret, None),
            _ => (name, None, ret),
        };
        Some(JMember {
            kind: kind.into(),
            name,
            modifiers: ordered(modifiers),
            annotations,
            deprecated: docs.deprecated,
            doc: doc_comment(&docs),
            type_parameters,
            return_type,
            var_args,
            default_value: docs.default.clone(),
            parameters,
            throws,
            ty,
            constant_value,
        })
    }

    /// One class page, or None when the page is not a class page.
    fn class_page(doc: &Html, consts: &BTreeMap<String, (String, String)>) -> Option<JType> {
        let sig = doc.select(&sel("div.type-signature")).next()?;
        let title = doc
            .select(&sel("div.header h1"))
            .next()?
            .value()
            .attr("title")?;
        let simple = title.split_whitespace().next_back()?.to_string();
        let kind = kind_of(title);
        let package = package_of(doc);
        let qn = if package.is_empty() {
            simple.clone()
        } else {
            format!("{package}.{simple}")
        };
        let scope = doc
            .select(&sel("section.class-description"))
            .next()
            .unwrap_or_else(|| doc.root_element());
        let nested = scope
            .select(&sel("dl.notes dt"))
            .any(|dt| text_of(dt).starts_with("Enclosing"));
        let nesting = if nested { "MEMBER" } else { "TOP_LEVEL" };

        let name_el = sig.select(&sel("span.element-name")).next()?;
        let mut modifiers: Vec<String> = sig
            .select(&sel("span.modifiers"))
            .next()
            .map(|m| words(&text_of(m)))
            .unwrap_or_default()
            .into_iter()
            .filter(|w| {
                !matches!(
                    w.as_str(),
                    "class" | "interface" | "enum" | "record" | "@interface"
                )
            })
            .collect();
        match kind {
            "INTERFACE" => add_missing(&mut modifiers, &["abstract"]),
            "ANNOTATION_TYPE" => add_missing(&mut modifiers, &["abstract"]),
            "RECORD" => add_missing(&mut modifiers, &["final"]),
            _ => {}
        }
        if nested && kind != "CLASS" {
            add_missing(&mut modifiers, &["static"]);
        }
        let annotations = sig
            .select(&sel("span.annotations"))
            .next()
            .map(|a| split_annotations(&norm(&qtext(a))))
            .unwrap_or_default();
        let heritage_text = sig
            .select(&sel("span.extends-implements"))
            .next()
            .map(|e| norm(&qtext(e)))
            .unwrap_or_default();
        let (superclass, interfaces, permits) = heritage(&heritage_text, kind, &qn);

        let docs = docs_of(scope);
        let mut members: Vec<JMember> = Vec::new();
        if kind == "RECORD" {
            members.extend(record_components(sig, name_el));
        }
        for detail in doc.select(&sel("section.detail")) {
            let Some(mk) = detail_kind(detail) else {
                continue;
            };
            if let Some(m) = member(detail, mk, (kind, &qn), consts) {
                members.push(m);
            }
        }
        let type_parameters = name_type_params(&norm(&qtext(name_el)));
        Some(JType {
            kind: kind.into(),
            qualified_name: qn.clone(),
            nesting: nesting.into(),
            modifiers: ordered(modifiers),
            annotations,
            deprecated: docs.deprecated,
            doc: doc_comment(&docs),
            type_parameters,
            superclass,
            interfaces,
            permits,
            members,
        })
    }

    /// Reads the pages. Returns the class records and whether `constant-values.html` was given.
    pub(super) fn read(pages: &[&str]) -> Result<(Vec<JType>, bool)> {
        let parsed: Vec<Html> = pages.iter().map(|p| Html::parse_document(p)).collect();
        let mut consts = BTreeMap::new();
        let mut has_constants = false;
        for doc in &parsed {
            if doc
                .select(&sel("section.constants-summary"))
                .next()
                .is_some()
            {
                has_constants = true;
                constants(doc, &mut consts);
            }
        }
        let types: Vec<JType> = parsed
            .iter()
            .filter_map(|doc| class_page(doc, &consts))
            .collect();
        if types.is_empty() {
            bail!("no javadoc class pages in the java HTML input");
        }
        Ok((types, has_constants))
    }

    /// What this input cannot give for a symbol (see [`adapt_html`]).
    pub(super) fn omits(s: &Symbol, has_constants: bool) -> Vec<&'static str> {
        fn unknown(t: &TypeRef) -> bool {
            t.origin == Origin::Unknown || t.args.iter().any(unknown)
        }
        let mut out = vec!["internal_tags", "undocumented_annotations"];
        if matches!(s.kind, Kind::Method | Kind::Constructor) {
            out.push("synchronized_native");
        }
        if matches!(s.kind, Kind::Method | Kind::Constructor)
            && s.signature.as_ref().is_some_and(|g| !g.params.is_empty())
        {
            out.push("param_annotations");
        }
        if s.kind == Kind::Enum {
            out.push("enum_sealed");
        }
        if s.kind == Kind::Field
            && !has_constants
            && s.modifiers.iter().any(|m| m == "static")
            && s.modifiers.iter().any(|m| m == "final")
        {
            out.push("constant_values");
        }
        let mut refs: Vec<&TypeRef> = Vec::new();
        if let Some(t) = &s.ty {
            refs.push(t);
        }
        if let Some(g) = &s.signature {
            refs.extend(g.params.iter().filter_map(|p| p.ty.as_ref()));
            refs.extend(g.returns.iter());
            refs.extend(g.throws.iter());
        }
        refs.extend(s.supertypes.iter().map(|st| &st.ty));
        if refs.into_iter().any(unknown) {
            out.push("unlinked_type");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../../languages/java/fixtures/samples/api-sample.json");

    fn snap() -> Snapshot {
        adapt(SAMPLE).unwrap()
    }

    fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
    }

    #[test]
    fn counts_and_package() {
        let s = snap();
        assert_eq!(s.symbols.len(), 56);
        assert_eq!(s.symbols.iter().filter(|x| x.kind == Kind::Enum).count(), 2);
        assert_eq!(
            s.symbols
                .iter()
                .filter(|x| x.kind == Kind::EnumCase)
                .count(),
            7
        );
        assert_eq!(
            s.symbols
                .iter()
                .filter(|x| x.kind == Kind::Constructor)
                .count(),
            3
        );
        assert_eq!(s.package, "com.zitadel");
        assert_eq!(s.language, "java");
        assert!(s.symbols.windows(2).all(|w| w[0].id <= w[1].id));
    }

    #[test]
    fn generic_method_fully_checked() {
        let s = snap();
        let m = get(
            &s,
            "com.zitadel.ObjectSerializer#resolveOneOf(java.lang.String,java.util.List)",
        );
        assert_eq!(m.kind, Kind::Method);
        assert_eq!(m.visibility, Visibility::Public);
        assert_eq!(m.parent.as_deref(), Some("com.zitadel.ObjectSerializer"));
        assert_eq!(m.type_params.len(), 1);
        assert_eq!(m.type_params[0].name, "T");
        assert!(m.type_params[0].bounds.is_empty());
        let sig = m.signature.as_ref().unwrap();
        assert_eq!(sig.params.len(), 2);
        let c = &sig.params[1];
        assert_eq!(c.name, "candidates");
        let ty = c.ty.as_ref().unwrap();
        assert_eq!(ty.origin, Origin::Builtin);
        assert_eq!(ty.args.len(), 1);
        let f = &ty.args[0];
        assert_eq!(f.args.len(), 2);
        assert_eq!(f.args[0].text, "java.lang.String");
        assert_eq!(f.args[1].text, "T");
        assert_eq!(f.args[1].origin, Origin::TypeParam);
        assert_eq!(f.args[1].target, None);
        assert_eq!(sig.returns.as_ref().unwrap().text, "T");
    }

    #[test]
    fn varargs_nested_builder_and_internal_targets() {
        let s = snap();
        let b = "com.zitadel.auth.OAuthAuthenticator.OAuthAuthenticatorBuilder";
        let t = get(&s, b);
        assert_eq!(t.visibility, Visibility::Protected);
        assert_eq!(t.parent, None);
        assert_eq!(t.modifiers, vec!["abstract", "static"]);
        assert_eq!(t.type_params[0].bounds[0].target.as_deref(), Some(b));
        assert_eq!(t.type_params[0].bounds[0].origin, Origin::Internal);
        let m = get(&s, &format!("{b}#scopes(java.lang.String[])"));
        let p = &m.signature.as_ref().unwrap().params[0];
        assert_eq!(p.kind, ParamKind::Variadic);
        assert!(p.optional);
        assert_eq!(m.ext["varArgs"], json!(true));
        assert_eq!(m.ext["kind"], json!("METHOD"));
        assert_eq!(m.ext["returnType"], json!("T"));
    }

    #[test]
    fn enum_record_constant_and_supertypes() {
        let s = snap();
        let e = get(
            &s,
            "com.zitadel.model.OrganizationServiceGender#GENDER_FEMALE",
        );
        assert_eq!(e.kind, Kind::EnumCase);
        assert_eq!(e.ext["ordinal"], json!(1));
        assert!(
            get(&s, "com.zitadel.model.OrganizationServiceGender")
                .supertypes
                .is_empty()
        );
        let c = get(&s, "com.zitadel.ObjectSerializer#MAX_JSON_DEPTH");
        assert_eq!(c.kind, Kind::Constant);
        assert_eq!(c.value.as_deref(), Some("1000"));
        assert_eq!(c.ty.as_ref().unwrap().nullable, Some(false));
        let r = get(&s, "com.zitadel.ApiResult#data");
        assert_eq!(r.kind, Kind::Property);
        assert_eq!(r.ty.as_ref().unwrap().nullable, Some(true));
        let i = get(&s, "com.zitadel.ApiClient");
        assert_eq!(i.supertypes[0].relation, "extends");
        assert_eq!(i.supertypes[0].ty.origin, Origin::Builtin);
        let d = get(&s, "com.zitadel.ApiClient#close()");
        assert!(d.modifiers.contains(&"default".to_string()));
    }

    #[test]
    fn deprecation_and_internal() {
        let d = deprecation(
            false,
            &["@java.lang.Deprecated(since=\"2\", forRemoval=true)".into()],
            &Some(" x\n @deprecated use y\n".into()),
        )
        .unwrap();
        assert_eq!(d.since.as_deref(), Some("2"));
        assert!(d.for_removal);
        assert_eq!(d.message.as_deref(), Some("use y"));
        assert!(deprecation(false, &[], &None).is_none());
        assert!(is_internal(&["@com.x.Internal".into()], &None));
        assert!(!is_internal(&[], &Some("hi".into())));
        assert!(
            snap()
                .symbols
                .iter()
                .all(|s| s.deprecated.is_none() && !s.internal)
        );
    }

    #[test]
    fn type_parameter_references_are_typeparam() {
        let s = snap();
        let ret = get(
            &s,
            "com.zitadel.ObjectSerializer#resolveOneOf(java.lang.String,java.util.List)",
        )
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
        assert_eq!(ret.origin, Origin::TypeParam);
        assert_eq!(ret.target, None);
        let data = get(&s, "com.zitadel.ApiResult#data").ty.clone().unwrap();
        assert_eq!(data.origin, Origin::TypeParam);
        assert_eq!(data.target, None);
        // A member of a generic class uses the class-level parameter.
        let b = "com.zitadel.auth.OAuthAuthenticator.OAuthAuthenticatorBuilder";
        let scopes = get(&s, &format!("{b}#scopes(java.lang.String[])"));
        let ret = scopes.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.origin, Origin::TypeParam);
        // The List outer type stays Builtin; the type parameter sits two levels down.
        let list = get(
            &s,
            "com.zitadel.ObjectSerializer#resolveOneOf(java.lang.String,java.util.List)",
        )
        .signature
        .as_ref()
        .unwrap()
        .params[1]
            .ty
            .as_ref()
            .unwrap();
        assert_eq!(list.origin, Origin::Builtin);
        assert_eq!(list.args[0].args[1].origin, Origin::TypeParam);
    }

    #[test]
    fn own_package_types_missing_from_dump_are_internal() {
        let s = snap();
        // `com.zitadel.auth.OpenId` is in the package but not in the dump.
        let b = "com.zitadel.auth.OAuthAuthenticator.OAuthAuthenticatorBuilder";
        let open_id = get(&s, &format!("{b}#openId")).ty.as_ref().unwrap();
        assert_eq!(open_id.text, "com.zitadel.auth.OpenId");
        assert_eq!(open_id.origin, Origin::Internal);
        assert_eq!(open_id.target, None);
        // `com.zitadel.ApiHttpResponse` is a return type missing from the dump.
        let send = get(
            &s,
            "com.zitadel.ApiClient#sendRequest(java.lang.String,java.lang.String,java.util.Map,java.lang.Object)",
        );
        let ret = send.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target, None);
        // Types in the dump keep their target, including through an array.
        let values = get(&s, "com.zitadel.model.OrganizationServiceGender#values()");
        let arr = values.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(arr.origin, Origin::Internal);
        assert_eq!(
            arr.target.as_deref(),
            Some("com.zitadel.model.OrganizationServiceGender")
        );
    }

    #[test]
    fn stdlib_and_foreign_types_keep_their_origin() {
        let s = snap();
        let send = get(
            &s,
            "com.zitadel.ApiClient#sendRequest(java.lang.String,java.lang.String,java.util.Map,java.lang.Object)",
        );
        let headers = send.signature.as_ref().unwrap().params[2]
            .ty
            .as_ref()
            .unwrap();
        assert_eq!(headers.origin, Origin::Builtin);
        assert_eq!(headers.args[0].origin, Origin::Builtin);
        let foreign = parse_inner(
            "org.example.Widget<T>",
            &Ctx {
                types: BTreeSet::new(),
                package: "com.zitadel".into(),
                decl: BTreeMap::new(),
                vars: vec!["T".into()],
            },
        );
        assert_eq!(foreign.origin, Origin::External);
        assert_eq!(foreign.args[0].origin, Origin::TypeParam);
        let bare = parse_inner(
            "Widget",
            &Ctx {
                types: BTreeSet::new(),
                package: "com.zitadel".into(),
                decl: BTreeMap::new(),
                vars: vec![],
            },
        );
        assert_eq!(bare.origin, Origin::Unknown);
    }

    #[test]
    fn errors() {
        assert!(adapt("not json").is_err());
        assert!(adapt(r#"{"format":"other/1","types":[]}"#).is_err());
        let s = adapt(r#"{"format":"java-api/1","types":[]}"#).unwrap();
        assert!(s.symbols.is_empty());
    }

    const LEAK: &str = include_str!("../../../languages/java/fixtures/samples/leakdemo.json");

    #[test]
    fn leakdemo_hidden_type_is_internal() {
        let s = adapt(LEAK).unwrap();
        assert_eq!(s.package, "demo.lib");
        assert_eq!(
            get(&s, "demo.lib.Internals").visibility,
            Visibility::Internal
        );
        assert_eq!(get(&s, "demo.lib.Client").visibility, Visibility::Public);
        let peek = get(&s, "demo.lib.Client#peek()");
        assert_eq!(peek.visibility, Visibility::Public);
        let ret = peek
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .expect("return type");
        assert_eq!(ret.text, "demo.lib.Internals");
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target.as_deref(), Some("demo.lib.Internals"));
    }

    #[test]
    fn leakdemo_dependency_type_is_external() {
        let s = adapt(LEAK).unwrap();
        let ret = get(&s, "demo.lib.Client#headers()")
            .signature
            .clone()
            .unwrap()
            .returns
            .unwrap();
        assert_eq!(ret.text, "dep.Headers");
        assert_eq!(ret.origin, Origin::External);
        assert!(s.symbols.iter().all(|x| x.id != "dep.Headers"));
    }

    #[test]
    fn leakdemo_transport_interface_is_exposed() {
        let s = adapt(LEAK).unwrap();
        assert_eq!(get(&s, "demo.lib.Transport").kind, Kind::Interface);
        let ctor = get(&s, "demo.lib.Client#<init>(demo.lib.Transport)");
        assert_eq!(
            ctor.signature.as_ref().unwrap().params[0]
                .ty
                .as_ref()
                .unwrap()
                .target
                .as_deref(),
            Some("demo.lib.Transport")
        );
    }
}

#[cfg(test)]
mod html_tests {
    use super::*;

    /// A class page in the shape `javadoc -d` writes (JDK 25); `body` goes inside `main`.
    fn page(pkg: &str, heading: &str, body: &str) -> String {
        format!(
            r#"<html><head><meta name="description" content="declaration: package: {pkg}, x"></head>
<body><main role="main"><div class="header"><h1 title="{heading}" class="title">{heading}</h1></div>
{body}</main></body></html>"#
        )
    }

    const JAVA_LANG: &str =
        "https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang";

    fn shapes() -> String {
        page(
            "demo",
            "Interface Shapes",
            &format!(
                r##"<section class="class-description" id="class-description">
<dl class="notes"><dt>Type Parameters:</dt><dd><span id="type-param-T"><code>T</code> - the element type</span></dd></dl>
<div class="type-signature"><span class="annotations"><a href="{JAVA_LANG}/FunctionalInterface.html" title="class or interface in java.lang" class="external-link">@FunctionalInterface</a>
</span><span class="modifiers">public interface </span><span class="element-name type-name-label">Shapes&lt;T extends <a href="{JAVA_LANG}/Comparable.html" title="class or interface in java.lang" class="external-link">Comparable</a>&lt;T&gt;&gt;</span><span class="extends-implements">
extends <a href="{JAVA_LANG}/Iterable.html" title="class or interface in java.lang" class="external-link">Iterable</a>&lt;T&gt;, <a href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/Serializable.html" title="class or interface in java.io" class="external-link">Serializable</a></span></div>
<div class="block">A shape API.</div>
</section>
<section class="details"><ul class="details-list">
<li><section class="field-details" id="field-detail"><ul class="member-list"><li>
<section class="detail" id="DEFAULT_COUNT"><h3>DEFAULT_COUNT</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="modifiers">static final</span>&nbsp;<span class="return-type">int</span>&nbsp;<span class="element-name">DEFAULT_COUNT</span></div>
<div class="block">The default count.</div>
</div></section></li>
<li><section class="detail" id="BIG"><h3>BIG</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="modifiers">static final</span>&nbsp;<span class="return-type">long</span>&nbsp;<span class="element-name">BIG</span></div>
</div></section></li></ul></section></li>
<li><section class="method-details" id="method-detail"><ul class="member-list"><li>
<section class="detail" id="area(double)"><h3>area</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="return-type">double</span>&nbsp;<span class="element-name">area</span><wbr><span class="parameters">(double&nbsp;scale)</span>
     throws <span class="exceptions"><a href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/IOException.html" title="class or interface in java.io" class="external-link">IOException</a></span></div>
<div class="block">Area of the shape.</div>
<dl class="notes"><dt>Parameters:</dt><dd><code>scale</code> - the scale</dd><dt>Returns:</dt><dd>the area</dd><dt>Throws:</dt><dd><code><a href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/IOException.html" title="class or interface in java.io" class="external-link">IOException</a></code> - on failure</dd></dl>
</div></section></li>
<li><section class="detail" id="all(java.lang.String...)"><h3>all</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="modifiers">default</span>&nbsp;<span class="return-type"><a href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/List.html" title="class or interface in java.util" class="external-link">List</a>&lt;<a href="#type-param-T" title="type parameter in Shapes">T</a>&gt;</span>&nbsp;<span class="element-name">all</span><wbr><span class="parameters">(<a href="{JAVA_LANG}/String.html" title="class or interface in java.lang" class="external-link">String</a>...&nbsp;names)</span></div>
</div></section></li>
<li><section class="detail" id="old()"><h3>old</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="annotations"><a href="{JAVA_LANG}/Deprecated.html" title="class or interface in java.lang" class="external-link">@Deprecated</a>(<a href="{JAVA_LANG}/Deprecated.html#since()" title="class or interface in java.lang" class="external-link">since</a>="2.0",
    <a href="{JAVA_LANG}/Deprecated.html#forRemoval()" title="class or interface in java.lang" class="external-link">forRemoval</a>=true)
</span><span class="return-type">void</span>&nbsp;<span class="element-name">old</span>()</div>
<div class="deprecation-block"><span class="deprecated-label">Deprecated, for removal: This API element is subject to removal in a future version.</span></div>
</div></section></li>
<li><section class="detail" id="legacy(int,demo.Shapes.Map2)"><h3>legacy</h3><div class="horizontal-scroll">
<div class="member-signature"><span class="return-type">int</span>&nbsp;<span class="element-name">legacy</span><wbr><span class="parameters">(int&nbsp;a, <a href="Shapes.Map2.html" title="interface in demo">Shapes.Map2</a>&lt;<a href="#type-param-T" title="type parameter in Shapes">T</a>, ? super <a href="{JAVA_LANG}/Integer.html" title="class or interface in java.lang" class="external-link">Integer</a>&gt;&nbsp;b, <a href="https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Map.Entry.html" title="interface in java.util" class="external-link">Map.Entry</a>&lt;K,V&gt;&nbsp;e, <a href="Widget.html">Widget</a>&nbsp;w)</span></div>
<div class="deprecation-block"><span class="deprecated-label">Deprecated.</span>
<div class="deprecation-comment">use <a href="#area(double)"><code>area(double)</code></a> instead</div>
</div>
</div></section></li></ul></section></li></ul></section>"##
            ),
        )
    }

    fn consts() -> String {
        r#"<html><body><main><section class="constants-summary" id="demo"><h2>demo.*</h2>
<ul class="block-list"><li><div class="caption"><span>demo.Shapes</span></div>
<div class="summary-table three-column-summary">
<div class="table-header col-first">Modifier and Type</div>
<div class="table-header col-second">Constant Field</div>
<div class="table-header col-last">Value</div>
<div class="col-first even-row-color"><code id="demo.Shapes.DEFAULT_COUNT">public&nbsp;static&nbsp;final&nbsp;int</code></div>
<div class="col-second even-row-color"><code><a href="demo/Shapes.html#DEFAULT_COUNT">DEFAULT_COUNT</a></code></div>
<div class="col-last even-row-color"><code>3</code></div>
<div class="col-first odd-row-color"><code id="demo.Shapes.BIG">public&nbsp;static&nbsp;final&nbsp;long</code></div>
<div class="col-second odd-row-color"><code><a href="demo/Shapes.html#BIG">BIG</a></code></div>
<div class="col-last odd-row-color"><code>10L</code></div>
</div></li></ul></section></main></body></html>"#
            .to_string()
    }

    fn html_get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
    }

    fn omits(s: &Symbol) -> Vec<String> {
        s.ext["html_omits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn interface_page_reads_members_signatures_and_docs() {
        let page = shapes();
        let s = adapt_html(&[&page]).unwrap();
        assert_eq!(s.source.tool, "javadoc-html");
        assert_eq!(s.package, "demo");
        let i = html_get(&s, "demo.Shapes");
        assert_eq!(i.kind, Kind::Interface);
        assert_eq!(i.visibility, Visibility::Public);
        assert_eq!(i.modifiers, vec!["abstract"]);
        assert_eq!(i.type_params[0].name, "T");
        assert_eq!(i.type_params[0].bounds[0].text, "java.lang.Comparable<T>");
        assert_eq!(i.supertypes[0].relation, "extends");
        assert_eq!(i.supertypes[0].ty.text, "java.lang.Iterable<T>");
        assert_eq!(i.supertypes[1].ty.text, "java.io.Serializable");
        assert_eq!(i.annotations, vec!["@java.lang.FunctionalInterface"]);
        assert_eq!(
            i.docs.as_deref(),
            Some("A shape API.\n@param <T> the element type")
        );
        assert!(omits(i).contains(&"internal_tags".to_string()));

        // Interface methods are public and abstract unless default, static or private.
        let area = html_get(&s, "demo.Shapes#area(double)");
        assert_eq!(area.visibility, Visibility::Public);
        assert_eq!(area.modifiers, vec!["abstract"]);
        let sig = area.signature.as_ref().unwrap();
        assert_eq!(sig.returns.as_ref().unwrap().text, "double");
        assert_eq!(sig.throws[0].text, "java.io.IOException");
        let docs = area.docs.as_deref().unwrap();
        assert!(docs.contains("@return the area"));
        assert!(docs.contains("@throws java.io.IOException on failure"));

        let all = html_get(&s, "demo.Shapes#all(java.lang.String[])");
        assert_eq!(all.modifiers, vec!["default"]);
        let names = &all.signature.as_ref().unwrap().params[0];
        assert_eq!(names.kind, ParamKind::Variadic);
        assert_eq!(names.ty.as_ref().unwrap().text, "java.lang.String[]");
        let ret = all.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.args[0].origin, Origin::TypeParam);

        let old = html_get(&s, "demo.Shapes#old()");
        let dep = old.deprecated.as_ref().unwrap();
        assert!(dep.for_removal);
        assert_eq!(dep.since.as_deref(), Some("2.0"));
        assert_eq!(
            old.annotations,
            vec!["@java.lang.Deprecated(since=\"2.0\", forRemoval=true)"]
        );
    }

    #[test]
    fn deprecation_message_and_qualified_parameter_types() {
        let page = shapes();
        let s = adapt_html(&[&page]).unwrap();
        let legacy = html_get(
            &s,
            "demo.Shapes#legacy(int,demo.Shapes.Map2,java.util.Map.Entry,Widget)",
        );
        assert_eq!(
            legacy.deprecated.as_ref().unwrap().message.as_deref(),
            Some("use area(double) instead")
        );
        let params = &legacy.signature.as_ref().unwrap().params;
        let ty = |i: usize| params[i].ty.as_ref().unwrap();
        assert_eq!(ty(1).text, "demo.Shapes.Map2<T,? super java.lang.Integer>");
        assert_eq!(ty(1).origin, Origin::Internal);
        assert_eq!(ty(2).text, "java.util.Map.Entry<K,V>");
        // A type javadoc did not link keeps its simple name, so its origin is unknown.
        assert_eq!(ty(3).text, "Widget");
        assert!(omits(legacy).contains(&"unlinked_type".to_string()));
        assert!(
            !omits(html_get(&s, "demo.Shapes#area(double)")).contains(&"unlinked_type".to_string())
        );
    }

    #[test]
    fn constant_values_page_gives_constants_and_undoes_the_literal() {
        let page = shapes();
        let consts = consts();
        let s = adapt_html(&[page.as_str(), consts.as_str()]).unwrap();
        let big = html_get(&s, "demo.Shapes#BIG");
        assert_eq!(big.kind, Kind::Constant);
        assert_eq!(big.value.as_deref(), Some("10"));
        let dc = html_get(&s, "demo.Shapes#DEFAULT_COUNT");
        assert_eq!(dc.kind, Kind::Constant);
        assert_eq!(dc.value.as_deref(), Some("3"));
        assert!(!omits(dc).contains(&"constant_values".to_string()));
        // Without the constant page a static final field is a plain field, and the symbol says so.
        let s = adapt_html(&[page.as_str()]).unwrap();
        let dc = html_get(&s, "demo.Shapes#DEFAULT_COUNT");
        assert_eq!(dc.kind, Kind::Field);
        assert!(omits(dc).contains(&"constant_values".to_string()));
    }

    #[test]
    fn constant_literals_match_the_dump_spelling() {
        assert_eq!(html::constant_literal("String", "\"a\\\"b\""), "a\"b");
        assert_eq!(html::constant_literal("long", "10L"), "10");
        assert_eq!(html::constant_literal("float", "1.5f"), "1.5");
        assert_eq!(html::constant_literal("int", "-7"), "-7");
        assert_eq!(html::constant_literal("char", "'c'"), "c");
    }

    #[test]
    fn enum_page_has_constants_and_implicit_superclass() {
        let page = page(
            "demo",
            "Enum Class Color",
            r#"<section class="class-description"><div class="block">Colours.</div>
<div class="type-signature"><span class="modifiers">public enum </span><span class="element-name type-name-label">Color</span></div></section>
<section class="details"><ul class="details-list"><li><section class="constant-details" id="enum-constant-detail"><ul class="member-list">
<li><section class="detail" id="RED"><h3>RED</h3><div class="horizontal-scroll"><div class="member-signature"><span class="modifiers">public static final</span>&nbsp;<span class="return-type"><a href="Color.html" title="enum class in demo">Color</a></span>&nbsp;<span class="element-name">RED</span></div><div class="block">Red.</div></div></section></li>
<li><section class="detail" id="GREEN"><h3>GREEN</h3><div class="horizontal-scroll"><div class="member-signature"><span class="modifiers">public static final</span>&nbsp;<span class="return-type"><a href="Color.html" title="enum class in demo">Color</a></span>&nbsp;<span class="element-name">GREEN</span></div></div></section></li>
</ul></section></li></ul></section>"#,
        );
        let s = adapt_html(&[&page]).unwrap();
        let e = html_get(&s, "demo.Color");
        assert_eq!(e.kind, Kind::Enum);
        assert_eq!(e.visibility, Visibility::Public);
        assert_eq!(e.docs.as_deref(), Some("Colours."));
        assert!(e.supertypes.is_empty());
        assert_eq!(e.ext["superclass"], json!("java.lang.Enum<demo.Color>"));
        assert!(omits(e).contains(&"enum_sealed".to_string()));
        let green = html_get(&s, "demo.Color#GREEN");
        assert_eq!(green.kind, Kind::EnumCase);
        assert_eq!(green.ext["ordinal"], json!(1));
        assert_eq!(green.ty.as_ref().unwrap().text, "demo.Color");
        assert_eq!(green.visibility, Visibility::Public);
        assert_eq!(green.modifiers, vec!["static", "final"]);
    }

    #[test]
    fn record_page_has_components_and_final_modifier() {
        let page = page(
            "demo",
            "Record Class Point",
            &format!(
                r#"<section class="class-description"><div class="block">A point.</div>
<div class="type-signature"><span class="modifiers">public record </span><span class="element-name type-name-label">Point</span>(int&nbsp;x, <a href="{JAVA_LANG}/String.html" title="class or interface in java.lang" class="external-link">String</a>&nbsp;label)
<span class="extends-implements">implements <a href="{JAVA_LANG}/Comparable.html" title="class or interface in java.lang" class="external-link">Comparable</a>&lt;<a href="Point.html" title="class in demo">Point</a>&gt;</span></div></section>
<section class="details"><ul class="details-list"><li><section class="constructor-details" id="constructor-detail"><ul class="member-list"><li>
<section class="detail" id="&lt;init&gt;(int,java.lang.String)"><h3>Point</h3><div class="horizontal-scroll"><div class="member-signature"><span class="modifiers">public</span>&nbsp;<span class="element-name">Point</span><wbr><span class="parameters">(int&nbsp;x, <a href="{JAVA_LANG}/String.html" title="class or interface in java.lang" class="external-link">String</a>&nbsp;label)</span></div></div></section></li></ul></section></li></ul></section>"#
            ),
        );
        let s = adapt_html(&[&page]).unwrap();
        let p = html_get(&s, "demo.Point");
        assert_eq!(p.kind, Kind::Class);
        assert_eq!(p.ext["java_kind"], json!("record"));
        assert_eq!(p.modifiers, vec!["final"]);
        assert_eq!(p.supertypes[0].ty.text, "java.lang.Comparable<demo.Point>");
        assert!(
            p.supertypes
                .iter()
                .all(|st| st.ty.text != "java.lang.Record")
        );
        let x = html_get(&s, "demo.Point#x");
        assert_eq!(x.kind, Kind::Property);
        assert_eq!(x.ext["record_component"], json!(true));
        assert_eq!(x.visibility, Visibility::Public);
        assert_eq!(x.ty.as_ref().unwrap().text, "int");
        let ctor = html_get(&s, "demo.Point#<init>(int,java.lang.String)");
        assert_eq!(ctor.kind, Kind::Constructor);
        assert_eq!(
            ctor.signature.as_ref().unwrap().params[1]
                .ty
                .as_ref()
                .unwrap()
                .text,
            "java.lang.String"
        );
    }

    #[test]
    fn annotation_page_has_element_defaults_and_implicit_supertype() {
        let page = page(
            "demo",
            "Annotation Interface Level",
            r#"<section class="class-description"><div class="block">Levels.</div>
<div class="type-signature"><span class="modifiers">public @interface </span><span class="element-name type-name-label">Level</span></div></section>
<section class="details" id="annotation-interface-element-detail"><section class="member-details"><ul class="member-list"><li>
<section class="detail" id="value()"><h3>value</h3><div class="horizontal-scroll"><div class="member-signature"><span class="return-type">int</span>&nbsp;<span class="element-name">value</span></div>
<div class="block">The level.</div><dl class="notes"><dt>Default:</dt><dd>1</dd></dl></div></section></li></ul></section></section>"#,
        );
        let s = adapt_html(&[&page]).unwrap();
        let a = html_get(&s, "demo.Level");
        assert_eq!(a.kind, Kind::Annotation);
        assert_eq!(a.modifiers, vec!["abstract"]);
        assert_eq!(a.supertypes[0].ty.text, "java.lang.annotation.Annotation");
        let v = html_get(&s, "demo.Level#value()");
        assert_eq!(v.kind, Kind::Method);
        assert_eq!(v.visibility, Visibility::Public);
        assert_eq!(v.modifiers, vec!["abstract"]);
        assert_eq!(v.value.as_deref(), Some("1"));
        assert_eq!(v.docs.as_deref(), Some("The level."));
    }

    #[test]
    fn nested_type_is_member_and_static_and_non_class_pages_are_skipped() {
        let nested = page(
            "demo",
            "Annotation Interface Holder.Tag",
            r#"<section class="class-description"><dl class="notes"><dt>Enclosing class:</dt><dd><code><a href="Holder.html" title="class in demo">Holder</a></code></dd></dl>
<div class="type-signature"><span class="modifiers">public static @interface </span><span class="element-name type-name-label">Holder.Tag</span></div></section>"#,
        );
        let package_summary = page(
            "demo",
            "Package demo",
            r#"<section class="summary"><ul class="summary-list"></ul></section>"#,
        );
        let s = adapt_html(&[&package_summary, &nested]).unwrap();
        assert_eq!(s.symbols.len(), 1);
        let t = html_get(&s, "demo.Holder.Tag");
        assert_eq!(t.ext["nesting"], json!("MEMBER"));
        assert_eq!(t.modifiers, vec!["abstract", "static"]);
        assert!(adapt_html(&[&package_summary]).is_err());
    }

    #[test]
    fn parameter_text_is_split_into_types_names_and_varargs() {
        let (params, var) =
            html::parse_params("java.lang.String... names, @java.lang.Deprecated final int n");
        assert!(var);
        assert_eq!(params[0].ty, "java.lang.String[]");
        assert_eq!(params[0].name, "names");
        assert_eq!(params[1].ty, "int");
        assert_eq!(params[1].name, "n");
        assert_eq!(params[1].annotations, vec!["@java.lang.Deprecated"]);
    }
}
