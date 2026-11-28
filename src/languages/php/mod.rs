//! PHP adapter: converts the roave/better-reflection emitter JSON (`languages/php/code/extractor/dump-api.php`)
//! into the shared [`Snapshot`].
//!
//! Decisions:
//! - Ids are built from names only: `Ns\Cls`, `Ns\Cls::method()`, `Ns\Cls::$prop`, `Ns\Cls::CONST`
//!   (PHP has no overloading, so no parameter list in the id; enum cases share the `::NAME` form).
//! - The emitter lists a class once per source location, so duplicate class names are collapsed
//!   (first wins) and the drop is reported in `unresolved`.
//! - Docblocks are parsed here: `@internal` sets `internal`, `@deprecated` (and a native
//!   `#[Deprecated]` attribute or the emitter's `deprecated` flag) sets `deprecated`, `@throws`
//!   fills `signature.throws`. Docblock `@param`/`@return`/`@var` types (generics such as
//!   `array<string, string>`) go to `ext` (`param_doc_types`, `return_doc_type`, `doc_type`)
//!   because the native type stays the contract; docs text keeps the description only.
//! - Enum cases become `EnumCase` symbols (value as PHP source text); the enum's backing type is the
//!   symbol `ty`. Synthetic enum methods (`cases`, `from`, `tryFrom`) are kept (they are public API)
//!   and flagged with `ext.synthetic`.
//! - Interface `extends` lists arrive in `implements`; they are emitted with relation `extends`.
//!   Traits are `uses` supertypes. Trait members are not merged (the tool does not do it) and this
//!   is recorded in `unresolved`. Namespace-level functions arrive in `functions` and become
//!   `Function` symbols; namespace-level constants are never emitted and are recorded in `unresolved`.
//! - `TypeRef.origin`: scalars and pseudo-types are Builtin; classes found in the dump are Internal
//!   (with `target`); names under the package root that the dump lacks (the dump may be a subset) are
//!   Internal without `target`; global-namespace names and a list of well-known stdlib classes are
//!   Builtin; short relative names the input cannot place (unresolved `use` imports) stay Unknown; the
//!   rest are External. Relative docblock names are resolved against the declaring namespace only.
//! - Generic type parameters in scope (`@template` on the class or method, or on the enclosing class
//!   of a member) are `TypeParam` with no `target`, including inside `args` and the docblock `ext` types.
//! - The package name is the longest common namespace prefix of all classes.

pub mod phpdoc;

use crate::model::*;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Input {
    tool: Option<String>,
    classes: Option<Vec<Class>>,
    #[serde(default)]
    functions: Vec<Method>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Class {
    name: String,
    kind: String,
    #[serde(rename = "abstract")]
    is_abstract: bool,
    #[serde(rename = "final")]
    is_final: bool,
    readonly: bool,
    file: Option<String>,
    extends: Option<String>,
    implements: Vec<String>,
    traits: Vec<String>,
    #[serde(rename = "docComment")]
    doc_comment: Option<String>,
    attributes: Vec<Attr>,
    deprecated: bool,
    #[serde(rename = "backingType")]
    backing_type: Option<Ty>,
    cases: Vec<Case>,
    constants: Vec<Const>,
    properties: Vec<Prop>,
    methods: Vec<Method>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(super) struct Attr {
    name: String,
    args: Value,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Ty {
    #[serde(rename = "type")]
    text: String,
    kind: Option<String>,
    nullable: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Case {
    name: String,
    value: Value,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Const {
    name: String,
    visibility: String,
    #[serde(rename = "final")]
    is_final: bool,
    #[serde(rename = "type")]
    ty: Option<Ty>,
    value: Value,
    #[serde(rename = "docComment")]
    doc_comment: Option<String>,
    deprecated: bool,
    attributes: Vec<Attr>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Prop {
    name: String,
    visibility: String,
    #[serde(rename = "static")]
    is_static: bool,
    readonly: bool,
    promoted: bool,
    #[serde(rename = "type")]
    ty: Option<Ty>,
    #[serde(rename = "hasDefault")]
    has_default: bool,
    default: Value,
    #[serde(rename = "docComment")]
    doc_comment: Option<String>,
    deprecated: bool,
    attributes: Vec<Attr>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Method {
    name: String,
    visibility: String,
    #[serde(rename = "static")]
    is_static: bool,
    #[serde(rename = "abstract")]
    is_abstract: bool,
    #[serde(rename = "final")]
    is_final: bool,
    #[serde(rename = "returnByRef")]
    return_by_ref: bool,
    #[serde(rename = "returnType")]
    return_type: Option<Ty>,
    parameters: Vec<Parameter>,
    #[serde(rename = "docComment")]
    doc_comment: Option<String>,
    deprecated: bool,
    attributes: Vec<Attr>,
    line: Option<u64>,
    synthetic: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Parameter {
    name: String,
    position: Option<u64>,
    #[serde(rename = "type")]
    ty: Option<Ty>,
    optional: bool,
    variadic: bool,
    #[serde(rename = "byRef")]
    by_ref: bool,
    promoted: bool,
    default: Option<Value>,
    attributes: Vec<Attr>,
}

const PSEUDO: &[&str] = &[
    "int",
    "integer",
    "string",
    "bool",
    "boolean",
    "float",
    "double",
    "array",
    "mixed",
    "void",
    "null",
    "never",
    "object",
    "callable",
    "iterable",
    "self",
    "static",
    "parent",
    "false",
    "true",
    "resource",
    "scalar",
    "numeric",
    "list",
    "non-empty-array",
    "non-empty-list",
    "class-string",
    "callable-string",
    "positive-int",
    "negative-int",
    "non-empty-string",
    "numeric-string",
    "array-key",
    "int-mask",
    "key-of",
    "value-of",
    "literal-string",
    "truthy-string",
    "$this",
];

const STDLIB: &[&str] = &[
    "ArrayAccess",
    "ArrayIterator",
    "ArrayObject",
    "BackedEnum",
    "Closure",
    "Countable",
    "DateInterval",
    "DateTime",
    "DateTimeImmutable",
    "DateTimeInterface",
    "DateTimeZone",
    "Error",
    "Exception",
    "Generator",
    "InvalidArgumentException",
    "Iterator",
    "IteratorAggregate",
    "JsonException",
    "JsonSerializable",
    "LengthException",
    "LogicException",
    "OutOfBoundsException",
    "OutOfRangeException",
    "OverflowException",
    "RangeException",
    "RuntimeException",
    "SplFileObject",
    "SplObjectStorage",
    "Stringable",
    "Throwable",
    "Traversable",
    "TypeError",
    "UnderflowException",
    "UnexpectedValueException",
    "UnitEnum",
    "ValueError",
    "WeakMap",
    "BadFunctionCallException",
    "BadMethodCallException",
    "DomainException",
    "stdClass",
];

pub(super) struct Ctx {
    /// lowercase fqcn -> canonical fqcn
    pub(super) classes: BTreeMap<String, String>,
    pub(super) package: String,
}

impl Ctx {
    fn origin(&self, name: &str, fq: bool, ns: &str) -> (Origin, Option<String>) {
        let bare = name.trim_start_matches('\\');
        let lower = bare.to_ascii_lowercase();
        if PSEUDO.contains(&lower.as_str()) {
            return (Origin::Builtin, None);
        }
        let global = fq || name.starts_with('\\');
        let candidates: Vec<String> = if global || ns.is_empty() {
            vec![bare.to_string()]
        } else {
            vec![format!("{ns}\\{bare}"), bare.to_string()]
        };
        for c in &candidates {
            if let Some(t) = self.classes.get(&c.to_ascii_lowercase()) {
                return (Origin::Internal, Some(t.clone()));
            }
        }
        if STDLIB.iter().any(|s| s.eq_ignore_ascii_case(bare)) && (global || !bare.contains('\\')) {
            return (Origin::Builtin, None);
        }
        if !bare.contains('\\') {
            return if global {
                (Origin::Builtin, None)
            } else {
                (Origin::Unknown, None)
            };
        }
        if !self.package.is_empty() && bare.starts_with(&format!("{}\\", self.package)) {
            return (Origin::Internal, None);
        }
        (Origin::External, None)
    }

    /// Parse a type string (native or docblock) into a [`TypeRef`].
    pub(super) fn type_ref(
        &self,
        text: &str,
        fq: bool,
        ns: &str,
        nullable: Option<bool>,
    ) -> TypeRef {
        let text = norm_ws(text);
        let mut t = self.parse(&text, fq, ns);
        if nullable.is_some() {
            t.nullable = nullable;
        } else if t.nullable.is_none() {
            t.nullable = Some(
                t.text.starts_with('?')
                    || split_top(&t.text, '|')
                        .iter()
                        .any(|p| p.eq_ignore_ascii_case("null")),
            );
        }
        t
    }

    fn parse(&self, text: &str, fq: bool, ns: &str) -> TypeRef {
        let text = text.trim();
        let unions = split_top(text, '|');
        if unions.len() > 1 {
            let mut t = TypeRef::text(text);
            t.args = unions.iter().map(|p| self.parse(p, fq, ns)).collect();
            return t;
        }
        let inters = split_top(text, '&');
        if inters.len() > 1 {
            let mut t = TypeRef::text(text);
            t.args = inters.iter().map(|p| self.parse(p, fq, ns)).collect();
            return t;
        }
        if let Some(rest) = text.strip_prefix('?') {
            let mut t = self.parse(rest, fq, ns);
            t.text = text.to_string();
            t.nullable = Some(true);
            return t;
        }
        if text.starts_with('(') && text.ends_with(')') {
            return self.parse(&text[1..text.len() - 1], fq, ns);
        }
        if let Some(inner) = text.strip_suffix("[]") {
            let mut t = TypeRef::text(text);
            t.origin = Origin::Builtin;
            t.args = vec![self.parse(inner, fq, ns)];
            return t;
        }
        let (base, args) = match text.find('<') {
            Some(i) if text.ends_with('>') => (&text[..i], Some(&text[i + 1..text.len() - 1])),
            _ => (text, None),
        };
        let (origin, target) = self.origin(base, fq, ns);
        let mut t = TypeRef::text(text);
        t.origin = origin;
        t.target = target;
        if let Some(a) = args {
            t.args = split_top(a, ',')
                .iter()
                .map(|p| self.parse(p, fq, ns))
                .collect();
        }
        t
    }
}

fn norm_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Split on `sep` at nesting depth 0 (`<>`, `()`, `{}`, `[]`).
fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = vec![];
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in s.chars() {
        match ch {
            '<' | '(' | '{' | '[' => depth += 1,
            '>' | ')' | '}' | ']' => depth -= 1,
            _ => {}
        }
        if ch == sep && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    out.push(cur.trim().to_string());
    out
}

pub(super) struct DocTag {
    pub(super) name: String,
    pub(super) body: String,
}

pub(super) struct Doc {
    pub(super) description: String,
    pub(super) tags: Vec<DocTag>,
}

fn parse_doc(raw: &str) -> Doc {
    let mut lines: Vec<String> = vec![];
    for l in raw.lines() {
        let l = l.trim();
        let l = l.strip_prefix("/**").unwrap_or(l);
        let l = l.strip_suffix("*/").unwrap_or(l);
        let l = l.trim();
        let l = l.strip_prefix('*').unwrap_or(l);
        lines.push(l.strip_prefix(' ').unwrap_or(l).trim_end().to_string());
    }
    let mut desc: Vec<String> = vec![];
    let mut tags: Vec<DocTag> = vec![];
    for l in lines {
        let t = l.trim_start();
        if let Some(rest) = t.strip_prefix('@') {
            let (n, b) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
            tags.push(DocTag {
                name: n.to_string(),
                body: b.trim().to_string(),
            });
        } else if let Some(last) = tags.last_mut() {
            if !t.is_empty() {
                last.body.push(' ');
                last.body.push_str(t);
            }
        } else {
            desc.push(l);
        }
    }
    let description = desc.join("\n").trim().to_string();
    Doc { description, tags }
}

/// Take a leading type token (balanced brackets) and the remainder.
pub(super) fn take_type(body: &str) -> (String, String) {
    let mut depth = 0i32;
    let mut end = body.len();
    for (i, ch) in body.char_indices() {
        match ch {
            '<' | '(' | '{' | '[' => depth += 1,
            '>' | ')' | '}' | ']' => depth -= 1,
            c if c.is_whitespace() && depth == 0 => {
                end = i;
                break;
            }
            _ => {}
        }
    }
    (body[..end].to_string(), body[end..].trim().to_string())
}

pub(super) fn deprecation(doc: Option<&Doc>, flag: bool, attrs: &[Attr]) -> Option<Deprecation> {
    let tag = doc.and_then(|d| d.tags.iter().find(|t| t.name == "deprecated"));
    let attr = attrs.iter().find(|a| {
        a.name
            .trim_start_matches('\\')
            .eq_ignore_ascii_case("Deprecated")
    });
    if tag.is_none() && attr.is_none() && !flag {
        return None;
    }
    let mut since = None;
    let mut message = None;
    if let Some(t) = tag {
        let b = t.body.trim();
        let (first, rest) = b.split_once(' ').unwrap_or((b, ""));
        if first.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            since = Some(first.to_string());
            if !rest.is_empty() {
                message = Some(rest.trim().to_string());
            }
        } else if !b.is_empty() {
            message = Some(b.to_string());
        }
    }
    if message.is_none()
        && let Some(a) = attr
    {
        message = a
            .args
            .get("message")
            .or_else(|| a.args.get("0"))
            .and_then(|v| v.as_str())
            .map(String::from);
    }
    Some(Deprecation {
        message,
        since,
        for_removal: false,
    })
}

fn php_literal(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(php_literal).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(o) => format!(
            "[{}]",
            o.iter()
                .map(|(k, v)| format!("'{}' => {}", k, php_literal(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

pub(super) fn vis(s: &str) -> Visibility {
    match s {
        "public" => Visibility::Public,
        "protected" => Visibility::Protected,
        "private" => Visibility::Private,
        _ => Visibility::Unknown,
    }
}

fn annotations(attrs: &[Attr]) -> Vec<String> {
    attrs
        .iter()
        .map(|a| {
            let empty = a.args.is_null()
                || a.args.as_array().is_some_and(|x| x.is_empty())
                || a.args.as_object().is_some_and(|x| x.is_empty());
            if empty {
                format!("#[{}]", a.name)
            } else {
                format!("#[{}({})]", a.name, php_literal(&a.args))
            }
        })
        .collect()
}

pub(super) fn ns_of(fqcn: &str) -> &str {
    fqcn.rsplit_once('\\').map_or("", |(n, _)| n)
}

pub(super) fn common_namespace(names: &[&str]) -> String {
    let mut it = names.iter().map(|n| {
        ns_of(n)
            .split('\\')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
    });
    let Some(mut prefix) = it.next() else {
        return String::new();
    };
    for segs in it {
        let n = prefix
            .iter()
            .zip(segs.iter())
            .take_while(|(a, b)| a == b)
            .count();
        prefix.truncate(n);
    }
    prefix.join("\\")
}

struct DocInfo {
    doc: Option<Doc>,
}

fn base_symbol(
    id: String,
    kind: Kind,
    name: &str,
    parent: Option<&str>,
    raw_doc: &Option<String>,
    flag: bool,
    attrs: &[Attr],
) -> (Symbol, DocInfo) {
    let mut s = Symbol::new(id, kind, name);
    s.parent = parent.map(String::from);
    let doc = raw_doc.as_deref().map(parse_doc);
    s.deprecated = deprecation(doc.as_ref(), flag, attrs);
    s.internal = doc
        .as_ref()
        .is_some_and(|d| d.tags.iter().any(|t| t.name == "internal"));
    s.docs = doc
        .as_ref()
        .map(|d| d.description.clone())
        .filter(|d| !d.is_empty());
    s.annotations = annotations(attrs);
    (s, DocInfo { doc })
}

/// `@template` / `@template-covariant` tags of a class or method docblock.
pub(super) fn template_params(ctx: &Ctx, doc: Option<&Doc>, ns: &str) -> Vec<TypeParam> {
    let Some(doc) = doc else {
        return vec![];
    };
    let mut out = vec![];
    for t in doc
        .tags
        .iter()
        .filter(|t| t.name == "template" || t.name == "template-covariant")
    {
        let mut it = t.body.split_whitespace();
        if let Some(n) = it.next() {
            let bounds = if it.next() == Some("of") {
                it.next()
                    .map(|b| vec![ctx.type_ref(b, false, ns, None)])
                    .unwrap_or_default()
            } else {
                vec![]
            };
            out.push(TypeParam {
                name: n.into(),
                bounds,
                variance: (t.name != "template").then(|| "covariant".into()),
                default: None,
            });
        }
    }
    out
}

/// Set `TypeParam` (no target) on every reference to a type parameter in scope.
fn mark_ref(t: &mut TypeRef, scope: &[String]) {
    let bare = t.text.trim_start_matches('?');
    if scope.iter().any(|n| n == bare) {
        t.origin = Origin::TypeParam;
        t.target = None;
    }
    for a in &mut t.args {
        mark_ref(a, scope);
    }
}

/// Apply [`mark_ref`] to every type of a symbol, including the docblock types kept in `ext`.
fn mark_symbol(s: &mut Symbol, scope: &[String]) {
    if let Some(t) = s.ty.as_mut() {
        mark_ref(t, scope);
    }
    for sup in &mut s.supertypes {
        mark_ref(&mut sup.ty, scope);
    }
    if let Some(sig) = s.signature.as_mut() {
        for p in &mut sig.params {
            if let Some(t) = p.ty.as_mut() {
                mark_ref(t, scope);
            }
        }
        if let Some(t) = sig.returns.as_mut() {
            mark_ref(t, scope);
        }
        for t in &mut sig.throws {
            mark_ref(t, scope);
        }
    }
    for key in ["doc_type", "return_doc_type"] {
        if let Some(v) = s.ext.get_mut(key)
            && let Ok(mut t) = serde_json::from_value::<TypeRef>(v.clone())
        {
            mark_ref(&mut t, scope);
            *v = json!(t);
        }
    }
    if let Some(v) = s.ext.get_mut("param_doc_types")
        && let Ok(mut m) = serde_json::from_value::<BTreeMap<String, TypeRef>>(v.clone())
    {
        for t in m.values_mut() {
            mark_ref(t, scope);
        }
        *v = json!(m);
    }
}

/// Type parameters in scope for each symbol: its own, then its parent class's.
pub(super) fn mark_type_params(symbols: &mut [Symbol]) {
    let class_tps: BTreeMap<String, Vec<String>> = symbols
        .iter()
        .filter(|s| !s.type_params.is_empty())
        .map(|s| {
            (
                s.id.clone(),
                s.type_params.iter().map(|t| t.name.clone()).collect(),
            )
        })
        .collect();
    for s in symbols.iter_mut() {
        let mut scope: Vec<String> = s.type_params.iter().map(|t| t.name.clone()).collect();
        if let Some(p) = &s.parent
            && let Some(names) = class_tps.get(p)
        {
            scope.extend(names.iter().cloned());
        }
        if !scope.is_empty() {
            mark_symbol(s, &scope);
        }
    }
}

/// Keep the original input values (visibility, docblock, flags, type kinds) in `ext`, keyed by
/// the input field name, because the model holds only converted forms of them.
fn raw_ext(s: &mut Symbol, vis: &str, doc: &Option<String>, ty: Option<&Ty>, ret: Option<&Ty>) {
    if !vis.is_empty() {
        s.ext.insert("visibility".into(), json!(vis));
    }
    if let Some(d) = doc {
        s.ext.insert("docComment".into(), json!(d));
    }
    if let Some(k) = ty.and_then(|t| t.kind.as_ref()) {
        s.ext.insert("type_kind".into(), json!(k));
    }
    if let Some(k) = ret.and_then(|t| t.kind.as_ref()) {
        s.ext.insert("returnType_kind".into(), json!(k));
    }
    if ty.is_some_and(|t| t.nullable) {
        s.ext.insert("type_nullable".into(), json!(true));
    }
    if ret.is_some_and(|t| t.nullable) {
        s.ext.insert("returnType_nullable".into(), json!(true));
    }
}

fn native_ty(ctx: &Ctx, t: &Ty, ns: &str) -> TypeRef {
    ctx.type_ref(&t.text, true, ns, Some(t.nullable))
}

fn doc_type_ext(ctx: &Ctx, tag_body: &str, ns: &str) -> Option<Value> {
    let (ty, _) = take_type(tag_body);
    if ty.is_empty() || ty.starts_with('$') {
        return None;
    }
    serde_json::to_value(ctx.type_ref(&ty, false, ns, None)).ok()
}

/// One callable of the dump: a method of `owner`, or a namespace-level function when `owner` is
/// `None`. Both carry the same fields, so one builder reads both.
fn callable(ctx: &Ctx, owner: Option<&Class>, m: &Method, ns: &str) -> Symbol {
    let kind = match owner {
        None => Kind::Function,
        Some(_) if m.name.eq_ignore_ascii_case("__construct") => Kind::Constructor,
        Some(_) => Kind::Method,
    };
    let owner_name = owner.map(|c| c.name.as_str());
    let owner_kind = owner.map_or("", |c| c.kind.as_str());
    let (mut s, d) = base_symbol(
        match owner_name {
            Some(name) => format!("{name}::{}()", m.name),
            None => m.name.clone(),
        },
        kind,
        m.name.rsplit('\\').next().unwrap_or(&m.name),
        owner_name,
        &m.doc_comment,
        m.deprecated,
        &m.attributes,
    );
    s.visibility = vis(&m.visibility);
    s.type_params = template_params(&ctx, d.doc.as_ref(), ns);
    raw_ext(
        &mut s,
        &m.visibility,
        &m.doc_comment,
        None,
        m.return_type.as_ref(),
    );
    for (key, v) in [
        ("static", m.is_static),
        ("abstract", m.is_abstract),
        ("final", m.is_final),
        ("deprecated", m.deprecated),
    ] {
        if v {
            s.ext.insert(key.into(), json!(true));
        }
    }
    if m.is_static {
        s.modifiers.push("static".into());
    }
    if m.is_abstract && owner_kind != "interface" {
        s.modifiers.push("abstract".into());
    }
    if m.is_final {
        s.modifiers.push("final".into());
    }
    let mut params = vec![];
    let mut param_docs = BTreeMap::new();
    let mut raw_params = vec![];
    for p in &m.parameters {
        let mut o = serde_json::Map::new();
        o.insert("name".into(), json!(p.name));
        if let Some(n) = p.position {
            o.insert("position".into(), json!(n));
        }
        if let Some(k) = p.ty.as_ref().and_then(|t| t.kind.as_ref()) {
            o.insert("type_kind".into(), json!(k));
        }
        for (key, v) in [
            ("type_nullable", p.ty.as_ref().is_some_and(|t| t.nullable)),
            ("optional", p.optional),
            ("variadic", p.variadic),
            ("byRef", p.by_ref),
            ("promoted", p.promoted),
        ] {
            if v {
                o.insert(key.into(), json!(true));
            }
        }
        raw_params.push(Value::Object(o));
        let pk = if p.variadic {
            ParamKind::Variadic
        } else if p.by_ref {
            ParamKind::ByRef
        } else {
            ParamKind::Positional
        };
        let default = p.default.as_ref().map(|d| {
            if let Some(c) = d.get("const").and_then(|c| c.as_str()) {
                c.to_string()
            } else {
                php_literal(d.get("value").unwrap_or(&Value::Null))
            }
        });
        let _ = (&p.attributes, p.promoted);
        params.push(Param {
            name: p.name.clone(),
            kind: pk,
            ty: p.ty.as_ref().map(|t| native_ty(&ctx, t, ns)),
            optional: p.optional || p.variadic,
            default,
        });
    }
    let mut throws: Vec<TypeRef> = vec![];
    if let Some(doc) = &d.doc {
        for t in &doc.tags {
            match t.name.as_str() {
                "param" => {
                    let (ty, rest) = take_type(&t.body);
                    let n = rest
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .trim_start_matches(['&', '.'])
                        .trim_start_matches('$');
                    if !n.is_empty()
                        && !ty.starts_with('$')
                        && let Ok(v) = serde_json::to_value(ctx.type_ref(&ty, false, ns, None))
                    {
                        param_docs.insert(n.to_string(), v);
                    }
                }
                "return" => {
                    if let Some(v) = doc_type_ext(&ctx, &t.body, ns) {
                        s.ext.insert("return_doc_type".into(), v);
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
    }
    if !raw_params.is_empty() {
        s.ext.insert("parameters".into(), Value::Array(raw_params));
    }
    if !param_docs.is_empty() {
        s.ext.insert("param_doc_types".into(), json!(param_docs));
    }
    s.signature = Some(Signature {
        params,
        returns: m.return_type.as_ref().map(|t| native_ty(&ctx, t, ns)),
        throws,
    });
    if m.return_by_ref {
        s.ext.insert("returns_by_ref".into(), json!(true));
    }
    if m.synthetic {
        s.ext.insert("synthetic".into(), json!(true));
    }
    if let Some(l) = m.line {
        s.ext.insert("line".into(), json!(l));
    }
    s
}

pub fn adapt(input: &str) -> Result<Snapshot> {
    let parsed: Input =
        serde_json::from_str(input).context("php: input is not valid better-reflection JSON")?;
    let functions = parsed.functions;
    let Some(classes) = parsed.classes else {
        bail!("php: input has no `classes` array");
    };
    let mut unresolved: Vec<Unresolved> = vec![];
    let mut seen = BTreeSet::new();
    let mut uniq: Vec<&Class> = vec![];
    for c in &classes {
        if c.name.is_empty() {
            unresolved.push(Unresolved {
                symbol: None,
                reason: "class entry without a name skipped".into(),
            });
        } else if seen.insert(c.name.to_ascii_lowercase()) {
            uniq.push(c);
        } else {
            unresolved.push(Unresolved {
                symbol: Some(c.name.clone()),
                reason: "duplicate class entry in the dump ignored".into(),
            });
        }
    }
    let names: Vec<&str> = uniq.iter().map(|c| c.name.as_str()).collect();
    let ctx = Ctx {
        classes: uniq
            .iter()
            .map(|c| (c.name.to_ascii_lowercase(), c.name.clone()))
            .collect(),
        package: common_namespace(&names),
    };
    unresolved.push(Unresolved {
        symbol: None,
        reason: "the emitter does not dump namespace-level constants".into(),
    });

    let mut symbols: Vec<Symbol> = vec![];
    for c in uniq {
        let ns = ns_of(&c.name);
        let short = c.name.rsplit('\\').next().unwrap_or(&c.name);
        let kind = match c.kind.as_str() {
            "interface" => Kind::Interface,
            "trait" => Kind::Trait,
            "enum" => Kind::Enum,
            "class" => Kind::Class,
            other => {
                unresolved.push(Unresolved {
                    symbol: Some(c.name.clone()),
                    reason: format!("unknown class kind `{other}` mapped to class"),
                });
                Kind::Class
            }
        };
        let (mut cs, cdoc) = base_symbol(
            c.name.clone(),
            kind,
            short,
            None,
            &c.doc_comment,
            c.deprecated,
            &c.attributes,
        );
        cs.visibility = Visibility::Public;
        if c.is_abstract && kind == Kind::Class {
            cs.modifiers.push("abstract".into());
        }
        if c.is_final {
            cs.modifiers.push("final".into());
        }
        if c.readonly {
            cs.modifiers.push("readonly".into());
        }
        if let Some(e) = &c.extends {
            cs.supertypes.push(Supertype {
                relation: "extends".into(),
                ty: ctx.type_ref(e, true, ns, Some(false)),
            });
        }
        let rel = if kind == Kind::Interface {
            "extends"
        } else {
            "implements"
        };
        for i in &c.implements {
            cs.supertypes.push(Supertype {
                relation: rel.into(),
                ty: ctx.type_ref(i, true, ns, Some(false)),
            });
        }
        for t in &c.traits {
            cs.supertypes.push(Supertype {
                relation: "uses".into(),
                ty: ctx.type_ref(t, true, ns, Some(false)),
            });
        }
        if let Some(b) = &c.backing_type {
            cs.ty = Some(native_ty(&ctx, b, ns));
        }
        if let Some(f) = &c.file {
            cs.ext.insert("file".into(), json!(f));
        }
        raw_ext(&mut cs, "", &c.doc_comment, None, None);
        cs.ext.insert("kind".into(), json!(c.kind));
        if let Some(k) = c.backing_type.as_ref().and_then(|t| t.kind.as_ref()) {
            cs.ext.insert("backingType_kind".into(), json!(k));
        }
        for (k, v) in [
            ("abstract", c.is_abstract),
            ("final", c.is_final),
            ("readonly", c.readonly),
            ("deprecated", c.deprecated),
        ] {
            if v {
                cs.ext.insert(k.into(), json!(true));
            }
        }
        cs.type_params = template_params(&ctx, cdoc.doc.as_ref(), ns);
        if !c.traits.is_empty() {
            unresolved.push(Unresolved {
                symbol: Some(c.name.clone()),
                reason: "trait members are not merged into the using class by the tool".into(),
            });
        }
        symbols.push(cs);

        for k in &c.cases {
            let id = format!("{}::{}", c.name, k.name);
            let mut s = Symbol::new(id, Kind::EnumCase, &k.name);
            s.parent = Some(c.name.clone());
            s.visibility = Visibility::Public;
            if !k.value.is_null() {
                s.value = Some(php_literal(&k.value));
            }
            symbols.push(s);
        }
        for k in &c.constants {
            let (mut s, d) = base_symbol(
                format!("{}::{}", c.name, k.name),
                Kind::Constant,
                &k.name,
                Some(&c.name),
                &k.doc_comment,
                k.deprecated,
                &k.attributes,
            );
            s.visibility = vis(&k.visibility);
            if k.is_final {
                s.modifiers.push("final".into());
            }
            s.ty = k.ty.as_ref().map(|t| native_ty(&ctx, t, ns));
            raw_ext(&mut s, &k.visibility, &k.doc_comment, k.ty.as_ref(), None);
            for (key, v) in [("final", k.is_final), ("deprecated", k.deprecated)] {
                if v {
                    s.ext.insert(key.into(), json!(true));
                }
            }
            s.value = Some(php_literal(&k.value));
            if let Some(v) = d
                .doc
                .as_ref()
                .and_then(|d| d.tags.iter().find(|t| t.name == "var"))
                .and_then(|t| doc_type_ext(&ctx, &t.body, ns))
            {
                s.ext.insert("doc_type".into(), v);
            }
            symbols.push(s);
        }
        for p in &c.properties {
            let (mut s, d) = base_symbol(
                format!("{}::${}", c.name, p.name),
                Kind::Property,
                &p.name,
                Some(&c.name),
                &p.doc_comment,
                p.deprecated,
                &p.attributes,
            );
            s.visibility = vis(&p.visibility);
            if p.is_static {
                s.modifiers.push("static".into());
            }
            if p.readonly {
                s.modifiers.push("readonly".into());
            }
            s.ty = p.ty.as_ref().map(|t| native_ty(&ctx, t, ns));
            raw_ext(&mut s, &p.visibility, &p.doc_comment, p.ty.as_ref(), None);
            for (key, v) in [
                ("static", p.is_static),
                ("readonly", p.readonly),
                ("has_default", p.has_default),
                ("deprecated", p.deprecated),
            ] {
                if v {
                    s.ext.insert(key.into(), json!(true));
                }
            }
            if p.has_default {
                s.value = Some(php_literal(&p.default));
            }
            if p.promoted {
                s.ext.insert("promoted".into(), json!(true));
            }
            if let Some(v) = d
                .doc
                .as_ref()
                .and_then(|d| d.tags.iter().find(|t| t.name == "var"))
                .and_then(|t| doc_type_ext(&ctx, &t.body, ns))
            {
                s.ext.insert("doc_type".into(), v);
            }
            symbols.push(s);
        }
        for m in &c.methods {
            symbols.push(callable(&ctx, Some(c), m, ns));
        }
    }
    for f in &functions {
        let ns = ns_of(&f.name);
        symbols.push(callable(&ctx, None, f, ns));
    }
    mark_type_params(&mut symbols);
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "php".into(),
        package: ctx.package,
        source: SourceInfo {
            tool: parsed
                .tool
                .unwrap_or_else(|| "roave/better-reflection".into()),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str =
        include_str!("../../../languages/php/fixtures/samples/better-reflection.sample.json");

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
    fn counts_and_determinism() {
        let s = snap();
        assert_eq!(s.package, "Zitadel\\Client");
        assert_eq!(s.language, "php");
        let n = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
        assert_eq!(n(Kind::Class), 3);
        assert_eq!(n(Kind::Interface), 3);
        assert_eq!(n(Kind::Enum), 3);
        assert_eq!(n(Kind::EnumCase), 25);
        assert_eq!(s.symbols.len(), 84);
        let ids: Vec<_> = s.symbols.iter().map(|x| x.id.clone()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(ids, sorted);
        assert_eq!(snap(), s);
        assert!(s.unresolved.iter().any(|u| u.symbol.as_deref()
            == Some("Zitadel\\Client\\ApiClient")
            && u.reason.contains("duplicate")));
    }

    #[test]
    fn abstract_class_fully_checked() {
        let s = snap();
        let c = get(&s, "Zitadel\\Client\\AbstractApiClient");
        assert_eq!(c.kind, Kind::Class);
        assert_eq!(c.modifiers, vec!["abstract"]);
        assert_eq!(c.supertypes[0].relation, "implements");
        assert_eq!(c.supertypes[0].ty.origin, Origin::Internal);
        assert_eq!(
            c.supertypes[0].ty.target.as_deref(),
            Some("Zitadel\\Client\\ApiClient")
        );
        assert!(
            c.docs
                .as_ref()
                .unwrap()
                .starts_with("Transport-agnostic base")
        );

        let m = get(&s, "Zitadel\\Client\\AbstractApiClient::execute()");
        assert_eq!(m.visibility, Visibility::Protected);
        assert_eq!(m.modifiers, vec!["abstract"]);
        let sig = m.signature.as_ref().unwrap();
        assert_eq!(sig.params.len(), 4);
        assert_eq!(sig.params[0].name, "method");
        assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
        assert_eq!(sig.params[3].ty.as_ref().unwrap().nullable, Some(true));
        let r = sig.returns.as_ref().unwrap();
        assert_eq!(r.text, "Zitadel\\Client\\RawHttpResponse");
        assert_eq!(sig.throws.len(), 1);
        assert_eq!(sig.throws[0].text, "ApiException");
        assert_eq!(
            m.ext["param_doc_types"]["headers"]["args"]
                .as_array()
                .unwrap()
                .len(),
            2
        );

        let k = get(
            &s,
            "Zitadel\\Client\\AbstractApiClient::SENSITIVE_HEADER_NAMES",
        );
        assert_eq!(k.kind, Kind::Constant);
        assert_eq!(k.visibility, Visibility::Protected);
        assert_eq!(
            k.value.as_deref(),
            Some("['authorization', 'cookie', 'proxy-authorization']")
        );
        assert_eq!(k.ext["doc_type"]["args"][0]["text"], "string");

        let p = get(&s, "Zitadel\\Client\\AbstractApiClient::$transportOptions");
        assert!(p.modifiers.contains(&"readonly".to_string()));
        let t = p.ty.as_ref().unwrap();
        assert_eq!(t.origin, Origin::Internal);
        assert!(t.target.is_none());
        let p = get(&s, "Zitadel\\Client\\AbstractApiClient::$closed");
        assert_eq!(p.value.as_deref(), Some("false"));
    }

    #[test]
    fn constructor_union_default() {
        let s = snap();
        let c = get(&s, "Zitadel\\Client\\AbstractApiClient::__construct()");
        assert_eq!(c.kind, Kind::Constructor);
        let p = &c.signature.as_ref().unwrap().params[0];
        assert!(p.optional);
        assert_eq!(p.default.as_deref(), Some("null"));
        let t = p.ty.as_ref().unwrap();
        assert_eq!(t.args.len(), 2);
        assert_eq!(t.args[1].text, "null");
        assert_eq!(t.nullable, Some(true));
    }

    #[test]
    fn namespace_functions_become_function_symbols_with_their_parameters() {
        let input = r#"{"classes":[],"functions":[{"name":"N\\changed","returnByRef":true,"parameters":[{"name":"a","position":0,"byRef":true,"optional":false}]}]}"#;
        let s = adapt(input).unwrap();
        let f = get(&s, "N\\changed");
        assert_eq!(f.kind, Kind::Function);
        let sig = f.signature.as_ref().unwrap();
        assert_eq!(sig.params.len(), 1);
        assert_eq!(sig.params[0].kind, ParamKind::ByRef);
        assert!(!sig.params[0].optional);
        assert_eq!(f.ext.get("returns_by_ref"), Some(&json!(true)));
    }

    #[test]
    fn internal_tag_and_interface_extends() {
        let s = snap();
        let internal: Vec<_> = s.symbols.iter().filter(|x| x.internal).collect();
        assert!(!internal.is_empty());
        assert!(internal.iter().all(|x| x.kind == Kind::Method));
        let i = get(&s, "Zitadel\\Client\\Auth\\HttpAwareAuthenticator");
        assert_eq!(i.supertypes[0].relation, "extends");
        assert!(
            s.symbols
                .iter()
                .filter(|x| x.parent.is_some())
                .all(|x| x.visibility != Visibility::Unknown)
        );
    }

    #[test]
    fn enum_cases_and_synthetic_methods() {
        let s = snap();
        let e = get(&s, "Zitadel\\Client\\Models\\ActionServiceExecutionType");
        assert_eq!(e.kind, Kind::Enum);
        assert_eq!(e.ty.as_ref().unwrap().text, "string");
        let case = s
            .symbols
            .iter()
            .find(|x| x.kind == Kind::EnumCase && x.parent.as_deref() == Some(&e.id))
            .unwrap();
        assert!(case.value.as_ref().unwrap().starts_with('\''));
        assert!(s.symbols.iter().any(|x| x.ext.contains_key("synthetic")));
    }

    #[test]
    fn deprecation_from_docblock_and_attribute() {
        let input = r#"{"classes":[{"name":"A\\B","kind":"class","docComment":"/**\n * @deprecated 2.0 use C\n */","methods":[{"name":"f","visibility":"public","attributes":[{"name":"Deprecated","args":{"message":"x"}}]}]}]}"#;
        let s = adapt(input).unwrap();
        let d = get(&s, "A\\B").deprecated.as_ref().unwrap();
        assert_eq!(d.since.as_deref(), Some("2.0"));
        assert_eq!(d.message.as_deref(), Some("use C"));
        assert_eq!(
            get(&s, "A\\B::f()")
                .deprecated
                .as_ref()
                .unwrap()
                .message
                .as_deref(),
            Some("x")
        );
    }

    #[test]
    fn sample_type_missing_from_dump_is_internal_without_target() {
        let s = snap();
        let t = get(&s, "Zitadel\\Client\\AbstractApiClient::$transportOptions")
            .ty
            .as_ref()
            .unwrap();
        assert_eq!(t.text, "Zitadel\\Client\\TransportOptions");
        assert_eq!(t.origin, Origin::Internal);
        assert!(t.target.is_none());
    }

    #[test]
    fn own_namespace_type_missing_from_dump_is_internal() {
        let input = r#"{"classes":[{"name":"A\\Box","kind":"class","properties":[{"name":"missing","visibility":"public","type":{"type":"A\\Missing","kind":"ReflectionNamedType","nullable":true}}]}]}"#;
        let s = adapt(input).unwrap();
        let t = get(&s, "A\\Box::$missing").ty.as_ref().unwrap();
        assert_eq!(t.origin, Origin::Internal);
        assert!(t.target.is_none());
        assert_eq!(t.nullable, Some(true));
    }

    #[test]
    fn foreign_and_builtin_types_keep_their_origin() {
        let input = r#"{"classes":[{"name":"A\\Box","kind":"class","properties":[{"name":"foreign","visibility":"public","type":{"type":"Vendor\\Lib\\Thing","kind":"ReflectionNamedType","nullable":false}},{"name":"date","visibility":"public","type":{"type":"DateTime","kind":"ReflectionNamedType","nullable":false}},{"name":"text","visibility":"public","type":{"type":"string","kind":"ReflectionNamedType","nullable":false}}]}]}"#;
        let s = adapt(input).unwrap();
        let ty = |n: &str| get(&s, &format!("A\\Box::${n}")).ty.clone().unwrap();
        assert_eq!(ty("foreign").origin, Origin::External);
        assert_eq!(ty("date").origin, Origin::Builtin);
        assert_eq!(ty("text").origin, Origin::Builtin);
    }

    #[test]
    fn type_params_in_scope_are_type_param_without_target() {
        let input = r#"{"classes":[{"name":"A\\Box","kind":"class","docComment":"/** @template T */","properties":[{"name":"value","visibility":"private","type":{"type":"T","kind":"ReflectionNamedType","nullable":false}}],"methods":[{"name":"map","visibility":"public","docComment":"/**\n * @template U\n * @param T $item\n * @return array<U>\n */","returnType":{"type":"array","nullable":false}}]}]}"#;
        let s = adapt(input).unwrap();
        assert_eq!(get(&s, "A\\Box").type_params[0].name, "T");
        let p = get(&s, "A\\Box::$value").ty.as_ref().unwrap();
        assert_eq!(p.origin, Origin::TypeParam);
        assert!(p.target.is_none());
        let m = get(&s, "A\\Box::map()");
        assert_eq!(m.type_params[0].name, "U");
        assert_eq!(m.ext["param_doc_types"]["item"]["origin"], "type_param");
        let r = &m.ext["return_doc_type"];
        assert_eq!(r["origin"], "builtin");
        assert_eq!(r["args"][0]["origin"], "type_param");
        assert!(r["args"][0]["target"].is_null());
    }

    #[test]
    fn raw_input_fields_are_kept_in_ext() {
        let s = snap();
        let m = s
            .symbols
            .iter()
            .find(|x| x.ext.contains_key("returnType_kind"))
            .unwrap();
        assert_eq!(m.ext["returnType_kind"], "ReflectionNamedType");
        assert!(m.ext.contains_key("visibility"));
        assert!(!m.ext.contains_key("parameters") || m.ext["parameters"].is_array());
        assert!(
            s.symbols
                .iter()
                .any(|x| x.kind == Kind::Class && x.ext["kind"] == "class")
        );
    }

    #[test]
    fn malformed_input_errors() {
        assert!(adapt("not json").is_err());
        assert!(adapt("{}").is_err());
    }

    const LEAK: &str = include_str!("../../../languages/php/fixtures/samples/leakdemo.json");

    #[test]
    fn leak_demo_internal_external_and_interface_are_visible() {
        let s = adapt(LEAK).unwrap();
        let lib = "Demo\\Lib";
        let internals = get(&s, &format!("{lib}\\Internals"));
        assert!(internals.internal);
        let peek = get(&s, &format!("{lib}\\Client::peek()"));
        assert_eq!(peek.visibility, Visibility::Public);
        let r = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(
            (r.origin, r.target.as_deref()),
            (Origin::Internal, Some(internals.id.as_str()))
        );
        let headers = get(&s, &format!("{lib}\\Client::headers()"));
        let hr = headers
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap();
        assert_eq!(hr.text, "Dep\\Headers");
        assert_eq!((hr.origin, hr.target.as_deref()), (Origin::External, None));
        let transport = get(&s, &format!("{lib}\\Transport"));
        assert_eq!(transport.kind, Kind::Interface);
        let ctor = get(&s, &format!("{lib}\\Client::__construct()"));
        let p = &ctor.signature.as_ref().unwrap().params[0];
        let pt = p.ty.as_ref().unwrap();
        assert_eq!(
            (pt.origin, pt.target.as_deref()),
            (Origin::Internal, Some(transport.id.as_str()))
        );
        assert_eq!(
            get(&s, &format!("{lib}\\Client::reset()")).visibility,
            Visibility::Protected
        );
        assert_eq!(
            get(&s, &format!("{lib}\\Client::trace()")).visibility,
            Visibility::Private
        );
    }

    #[test]
    fn leak_demo_fully_qualified_names_are_not_own_namespace() {
        let ctx = Ctx {
            classes: BTreeMap::from([(
                "demo\\lib\\internals".to_string(),
                "Demo\\Lib\\Internals".to_string(),
            )]),
            package: "Demo\\Lib".into(),
        };
        let dep = ctx.parse("\\Dep\\Headers", false, "Demo\\Lib");
        assert_eq!((dep.origin, dep.target), (Origin::External, None));
        let own = ctx.parse("\\Demo\\Lib\\Internals", false, "Demo\\Lib");
        assert_eq!(
            (own.origin, own.target.as_deref()),
            (Origin::Internal, Some("Demo\\Lib\\Internals"))
        );
    }
}
