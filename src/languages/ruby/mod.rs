//! Ruby adapter: merges the YARD objects and RBS declarations emitted by `languages/ruby/code/extractor/emit.rb`
//! (the JSON path, [`adapt`]), or the pages `yard doc` writes (the HTML path, [`adapt_html`]: YARD
//! only, no RBS; see the `html` module).
//!
//! Decisions:
//! - Ids are built from names only: `A::B` (class/module/constant/alias), `A::B#m` (instance
//!   method or property), `A::B.m` (singleton method or property). Setter methods of attributes
//!   fold into the property id (`A#x=` -> `A#x`).
//! - Modules map to `Kind::Mixin`, `initialize` to `Kind::Constructor`, `attr_*` to
//!   `Kind::Property` (`readonly`/`writeonly` modifiers), singleton members get `static`.
//! - YARD and RBS entries for the same id are merged (reopened classes too). RBS is the authority
//!   for types and signatures; YARD supplies docs, tags, defaults, parameter names for unnamed RBS
//!   parameters and visibility (it models `private :x`). A disagreement is kept in
//!   `ext["visibility_conflict"]`. Without RBS, types come from YARD `@param`/`@return` tags,
//!   converted to RBS spelling (`Array<String>` -> `Array[String]`, `Boolean` -> `bool`).
//! - RBS method types are parsed (`[T] (?A a, *B, k: C, ?o: D, **E) ?{ (X) -> Y } -> R`). Only the
//!   first overload fills `signature`; all overloads are kept in `ext["rbs_overloads"]` when
//!   there is more than one. Unparsable types go to `Snapshot::unresolved`.
//! - `:nodoc:`, `@private` and `@api private` mark a symbol internal, and so do its members.
//!   Spec/test/vendor files and the RSpec/Minitest namespaces are dropped as noise.
//! - `TypeRef::origin`: `TypeParam` for RBS type variables in scope (the owning class, its
//!   enclosing namespaces, or the method's `[T]`), `Builtin` for core names, `Internal` when the
//!   name resolves to a symbol of the package (with `target`) or lies under the package root,
//!   whether qualified by it or written relative inside it. A name under the root that the dump
//!   lacks keeps no `target`, since the dump is a subset. Ruby gives no way to tell a dependency
//!   constant written relatively from a missing own one, so both are `Internal`. An absolute name
//!   (`::Dep::Headers`) whose root is another one is `External`, and only when the package root is
//!   known (one root among the dump's types); builtins and absolute names with no root stay as above.
//! - Implicit `Object` superclass is omitted. `@raise` tags become `throws`; other YARD tags are
//!   kept as `annotations`; `@example` goes to `ext["examples"]`. YARD's `dynamic` flag is
//!   ignored (unreliable). Output is sorted by id.

use crate::model::*;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize, Default)]
struct Input {
    format_version: Option<Value>,
    yard_version: Option<String>,
    rbs_version: Option<String>,
    #[serde(default)]
    yard: Vec<YObj>,
    #[serde(default)]
    rbs: Vec<RDecl>,
    /// Set by the HTML reader: the objects come from YARD's pages, which carry no RBS.
    #[serde(skip)]
    html: bool,
}

#[derive(Deserialize, Serialize, Default, Clone)]
struct Tag {
    #[serde(skip_serializing_if = "Option::is_none")]
    tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    types: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

#[derive(Deserialize, Default)]
struct YObj {
    kind: Option<String>,
    path: Option<String>,
    file: Option<String>,
    line: Option<u64>,
    superclass: Option<String>,
    #[serde(default)]
    includes: Vec<String>,
    #[serde(default)]
    extends: Vec<String>,
    #[serde(default)]
    prepends: Vec<String>,
    docstring: Option<String>,
    #[serde(default)]
    tags: Vec<Tag>,
    #[serde(default)]
    constants: Vec<YConst>,
    #[serde(default)]
    methods: Vec<YMethod>,
    #[serde(default)]
    attributes: Vec<YAttr>,
}

#[derive(Deserialize, Default)]
struct YConst {
    name: String,
    value: Option<String>,
    visibility: Option<String>,
    docstring: Option<String>,
}

#[derive(Deserialize, Default)]
struct YAttr {
    scope: Option<String>,
    name: String,
    #[serde(default)]
    read: bool,
    #[serde(default)]
    write: bool,
}

#[derive(Deserialize, Default, Clone)]
struct YParam {
    name: String,
    default: Option<String>,
}

#[derive(Deserialize, Default, Clone)]
struct YMethod {
    name: String,
    scope: Option<String>,
    visibility: Option<String>,
    file: Option<String>,
    line: Option<u64>,
    #[serde(default)]
    params: Vec<YParam>,
    alias_of: Option<String>,
    path: Option<String>,
    #[serde(default)]
    attr: bool,
    dynamic: Option<bool>,
    explicit: Option<bool>,
    #[serde(default)]
    deprecated: bool,
    docstring: Option<String>,
    #[serde(default)]
    tags: Vec<Tag>,
}

#[derive(Deserialize, Default)]
struct RDecl {
    kind: Option<String>,
    name: Option<String>,
    file: Option<String>,
    error: Option<String>,
    superclass: Option<String>,
    #[serde(default)]
    type_params: Vec<String>,
    #[serde(default)]
    members: Vec<RMember>,
    #[serde(rename = "type")]
    ty: Option<String>,
}

#[derive(Deserialize, Default)]
struct RMember {
    member: String,
    name: Option<String>,
    kind: Option<String>,
    visibility: Option<String>,
    #[serde(default)]
    overloads: Vec<String>,
    #[serde(default)]
    deprecated: bool,
    #[serde(rename = "type")]
    ty: Option<String>,
    old: Option<String>,
}

// ---------------------------------------------------------------- string helpers

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Index of the bracket closing the one at byte `start`.
fn matching(s: &str, start: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices().skip_while(|(i, _)| *i < start) {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Split on `sep` at bracket depth zero.
fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = vec![];
    let mut depth = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn strip_abs(s: &str) -> &str {
    s.trim().trim_start_matches("::")
}

fn is_ident(s: &str) -> bool {
    let mut cs = s.chars();
    matches!(cs.next(), Some(c) if c.is_ascii_lowercase() || c == '_')
        && cs.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '?' || c == '!')
}

/// Splits `Type name` into its parts; the name is the last top-level word when it looks like one.
fn split_name(t: &str) -> (String, Option<String>) {
    let mut depth = 0i32;
    let mut last = None;
    for (i, c) in t.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            c if c.is_whitespace() && depth == 0 => last = Some(i),
            _ => {}
        }
    }
    if let Some(i) = last {
        let before = t[..i].trim();
        let cand = t[i..].trim();
        if !before.is_empty()
            && is_ident(cand)
            && !before.ends_with('|')
            && !before.ends_with('&')
            && !before.ends_with("->")
        {
            return (before.to_string(), Some(cand.to_string()));
        }
    }
    (t.trim().to_string(), None)
}

const BUILTINS: &[&str] = &[
    "String",
    "Integer",
    "Float",
    "Numeric",
    "Hash",
    "Array",
    "Symbol",
    "Proc",
    "Object",
    "BasicObject",
    "Class",
    "Module",
    "Range",
    "Regexp",
    "Set",
    "Struct",
    "Time",
    "Date",
    "IO",
    "File",
    "Dir",
    "Exception",
    "StandardError",
    "ArgumentError",
    "RuntimeError",
    "NilClass",
    "TrueClass",
    "FalseClass",
    "Comparable",
    "Enumerable",
    "Enumerator",
    "Method",
    "Rational",
    "Complex",
    "Kernel",
    "Thread",
    "Mutex",
    "Fiber",
    "Random",
    "Encoding",
    "StringIO",
    "URI",
    "Pathname",
    "Logger",
    "Tempfile",
    "Boolean",
    "bool",
    "void",
    "untyped",
    "nil",
    "self",
    "top",
    "bot",
    "any",
    "boolish",
    "instance",
    "class",
    "true",
    "false",
    "singleton",
];

struct Ctx {
    known: BTreeSet<String>,
    root: Option<String>,
    /// Declared type parameter names per type id (`class Box[T]` gives `Box` -> `T`).
    class_tparams: BTreeMap<String, Vec<String>>,
}

impl Ctx {
    /// Type parameters in scope at `scope`: its own and those of every enclosing namespace.
    fn class_tvars(&self, scope: &str) -> Vec<String> {
        let mut out = vec![];
        let mut sc = scope;
        loop {
            if let Some(v) = self.class_tparams.get(sc) {
                out.extend(v.iter().cloned());
            }
            if sc.is_empty() {
                return out;
            }
            sc = sc.rfind("::").map_or("", |i| &sc[..i]);
        }
    }

    fn resolve(&self, name: &str, scope: &str) -> Option<String> {
        let n = name.trim();
        if let Some(abs) = n.strip_prefix("::") {
            return self.known.contains(abs).then(|| abs.to_string());
        }
        let mut sc = scope;
        loop {
            let cand = if sc.is_empty() {
                n.to_string()
            } else {
                format!("{sc}::{n}")
            };
            if self.known.contains(&cand) {
                return Some(cand);
            }
            if sc.is_empty() {
                return None;
            }
            sc = sc.rfind("::").map_or("", |i| &sc[..i]);
        }
    }

    fn base_origin(&self, base: &str, scope: &str, tv: &[String]) -> (Origin, Option<String>) {
        let b = base.trim();
        let first = b.chars().next().unwrap_or(' ');
        if matches!(first, ':' if !b.starts_with("::"))
            || matches!(first, '"' | '\'' | '^' | '{' | '[' | '`')
            || first.is_ascii_digit()
            || first == '-'
        {
            return (Origin::Builtin, None);
        }
        if tv.iter().any(|t| t == b) {
            return (Origin::TypeParam, None);
        }
        if let Some(t) = self.resolve(b, scope) {
            return (Origin::Internal, Some(t));
        }
        let s = strip_abs(b);
        if BUILTINS.contains(&s) || s.starts_with('_') {
            return (Origin::Builtin, None);
        }
        // Not in the dump, but under the package root: the dump is a subset, so the type is the
        // package's own. A relative name written inside the package resolves lexically into it.
        let head = s.split("::").next().unwrap_or(s);
        let scope_head = scope.split("::").next().unwrap_or(scope);
        let own_root = self.root.as_deref();
        if own_root == Some(head) || (!b.starts_with("::") && own_root == Some(scope_head)) {
            return (Origin::Internal, None);
        }
        // An absolute name under another root (`::Dep::Headers` when the package is `DemoLib`)
        // cannot be the package's own, so it belongs to a dependency.
        if b.starts_with("::") && own_root.is_some() {
            return (Origin::External, None);
        }
        (Origin::Unknown, None)
    }

    /// Builds a `TypeRef` from RBS type text, in the scope of the owning type `scope`.
    fn ty(&self, s: &str, scope: &str) -> TypeRef {
        self.ty_in(s, scope, &[])
    }

    /// Like [`Ctx::ty`], with the method's own type parameters (`extra`) also in scope.
    fn ty_in(&self, s: &str, scope: &str, extra: &[String]) -> TypeRef {
        let mut tv = self.class_tvars(scope);
        tv.extend(extra.iter().cloned());
        self.build(s, scope, &tv)
    }

    fn build(&self, s: &str, scope: &str, tv: &[String]) -> TypeRef {
        let text = norm(s);
        let parts = split_top(&text, '|');
        if parts.len() > 1 {
            let subs: Vec<TypeRef> = parts.iter().map(|p| self.build(p, scope, tv)).collect();
            let nullable = subs.iter().any(|t| t.nullable == Some(true));
            let rest: Vec<&TypeRef> = subs
                .iter()
                .filter(|t| t.origin != Origin::Builtin)
                .collect();
            let origin = if rest.is_empty() {
                Origin::Builtin
            } else if rest.iter().any(|t| t.origin == Origin::Internal) {
                Origin::Internal
            } else if rest.iter().all(|t| t.origin == Origin::TypeParam) {
                Origin::TypeParam
            } else {
                Origin::Unknown
            };
            return TypeRef {
                text,
                origin,
                target: None,
                args: vec![],
                nullable: Some(nullable),
            };
        }
        let mut core = text.as_str();
        let mut nullable = None;
        if core.len() > 1 && core.ends_with('?') && !core.starts_with('^') {
            core = &core[..core.len() - 1];
            nullable = Some(true);
        }
        if core.starts_with('(') && matching(core, 0) == Some(core.len() - 1) {
            let mut inner = self.build(&core[1..core.len() - 1], scope, tv);
            inner.text = text.clone();
            if nullable.is_some() {
                inner.nullable = nullable;
            }
            return inner;
        }
        let mut args = vec![];
        let mut base = core;
        if let Some(i) = core.find('[')
            && i > 0
            && core.ends_with(']')
            && !core.starts_with('{')
            && !core.starts_with('^')
        {
            base = &core[..i];
            args = split_top(&core[i + 1..core.len() - 1], ',')
                .iter()
                .map(|a| self.build(a, scope, tv))
                .collect();
        }
        let (origin, target) = self.base_origin(base, scope, tv);
        if base == "nil" {
            nullable = Some(true);
        } else if nullable.is_none()
            && (base == "bool"
                || (base != "Boolean"
                    && base
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_uppercase() || c == ':')))
        {
            nullable = Some(false);
        }
        TypeRef {
            text,
            origin,
            target,
            args,
            nullable,
        }
    }
}

/// YARD type notation to RBS spelling.
fn yard_types(types: &[String]) -> String {
    types
        .iter()
        .map(|t| {
            let t = t
                .replace("=>", ",")
                .replace(['<', '{'], "[")
                .replace(['>', '}'], "]");
            if t == "Boolean" {
                "bool".to_string()
            } else {
                t.replace("Boolean", "bool")
            }
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

// ---------------------------------------------------------------- RBS method types

struct PParam {
    name: Option<String>,
    kind: ParamKind,
    ty: String,
    optional: bool,
}

struct Parsed {
    tparams: Vec<TypeParam>,
    params: Vec<PParam>,
    block: Option<(bool, String)>,
    ret: String,
}

/// Splits one RBS type parameter (`unchecked out T < Bound`) into variance, name and bound.
fn split_tparam(p: &str) -> (Option<String>, String, Option<String>) {
    let mut p = p.trim();
    let mut variance = None;
    for w in ["unchecked ", "in ", "out "] {
        if let Some(r) = p.strip_prefix(w) {
            if w != "unchecked " {
                variance = Some(w.trim().to_string());
            }
            p = r.trim_start();
        }
    }
    match p.split_once('<') {
        Some((n, b)) => (variance, n.trim().to_string(), Some(b.trim().to_string())),
        None => (variance, p.trim().to_string(), None),
    }
}

fn parse_tparams(s: &str, ctx: &Ctx, scope: &str) -> Vec<TypeParam> {
    let parts: Vec<(Option<String>, String, Option<String>)> =
        split_top(s, ',').iter().map(|p| split_tparam(p)).collect();
    let names: Vec<String> = parts.iter().map(|p| p.1.clone()).collect();
    parts
        .into_iter()
        .map(|(variance, name, bound)| TypeParam {
            name,
            bounds: bound
                .map(|b| vec![ctx.ty_in(&b, scope, &names)])
                .unwrap_or_default(),
            variance,
            default: None,
        })
        .collect()
}

fn parse_param(p: &str) -> PParam {
    let mut t = p.trim();
    let mut optional = false;
    if let Some(x) = t.strip_prefix('?') {
        optional = true;
        t = x.trim_start();
    }
    if t == "..." {
        return PParam {
            name: Some("...".into()),
            kind: ParamKind::Variadic,
            ty: "untyped".into(),
            optional,
        };
    }
    let kind;
    if let Some(x) = t.strip_prefix("**") {
        kind = ParamKind::KeywordVariadic;
        t = x.trim_start();
    } else if let Some(x) = t.strip_prefix('*') {
        kind = ParamKind::Variadic;
        t = x.trim_start();
    } else {
        let n = t
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '?' || c == '!'))
            .unwrap_or(t.len());
        let rest = &t[n..];
        if n > 0 && rest.starts_with(':') && !rest[1..].starts_with(':') {
            return PParam {
                name: Some(t[..n].to_string()),
                kind: ParamKind::KeywordOnly,
                ty: rest[1..].trim().to_string(),
                optional,
            };
        }
        kind = ParamKind::Positional;
    }
    let (ty, name) = split_name(t);
    PParam {
        name,
        kind,
        ty,
        optional: optional || kind != ParamKind::Positional,
    }
}

fn parse_method_type(s: &str, ctx: &Ctx, scope: &str) -> Option<Parsed> {
    let mut r = s.trim();
    let mut tparams = vec![];
    if r.starts_with('[') {
        let end = matching(r, 0)?;
        tparams = parse_tparams(&r[1..end], ctx, scope);
        r = r[end + 1..].trim_start();
    }
    let mut params = vec![];
    if r.starts_with('(') {
        let end = matching(r, 0)?;
        params = split_top(&r[1..end], ',')
            .iter()
            .map(|p| parse_param(p))
            .collect();
        r = r[end + 1..].trim_start();
    }
    let mut block = None;
    let opt = r.starts_with("?{");
    if opt || r.starts_with('{') {
        let st = usize::from(opt);
        let end = matching(r, st)?;
        let inner = r[st + 1..end].trim();
        let text = if inner.starts_with('(') || inner.starts_with("->") {
            format!("^{inner}")
        } else {
            inner.to_string()
        };
        block = Some((opt, norm(&text)));
        r = r[end + 1..].trim_start();
    }
    let ret = r.strip_prefix("->")?.trim();
    if ret.is_empty() {
        return None;
    }
    Some(Parsed {
        tparams,
        params,
        block,
        ret: norm(ret),
    })
}

// ---------------------------------------------------------------- builder

fn vis(s: Option<&str>) -> Visibility {
    match s {
        Some("public") => Visibility::Public,
        Some("protected") => Visibility::Protected,
        Some("private") => Visibility::Private,
        _ => Visibility::Unknown,
    }
}

fn noisy(file: &str, name: &str) -> bool {
    let f = file.trim_start_matches("./");
    [
        "spec",
        "test",
        "vendor",
        "sig/spec",
        "sig/test",
        "sig/vendor",
    ]
    .iter()
    .any(|d| f.starts_with(&format!("{d}/")) || f.contains(&format!("/{d}/")))
        || matches!(
            strip_abs(name).split("::").next(),
            Some("RSpec" | "Minitest")
        )
}

fn is_internal(doc: &str, tags: &[Tag]) -> bool {
    doc.contains(":nodoc:")
        || tags.iter().any(|t| {
            let n = t.tag.as_deref();
            n == Some("private")
                || (n == Some("api") && t.text.as_deref().map(str::trim) == Some("private"))
        })
}

fn clean_doc(doc: &str) -> Option<String> {
    let d = doc.replace(":nodoc:", "");
    let d = d.trim();
    (!d.is_empty()).then(|| d.to_string())
}

fn deprecation(deprecated: bool, tags: &[Tag]) -> Option<Deprecation> {
    let tag = tags.iter().find(|t| t.tag.as_deref() == Some("deprecated"));
    if !deprecated && tag.is_none() {
        return None;
    }
    let message = tag
        .and_then(|t| t.text.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    Some(Deprecation {
        message: message.map(String::from),
        since: None,
        for_removal: false,
    })
}

fn tag_annotations(tags: &[Tag]) -> Vec<String> {
    const MAPPED: &[&str] = &[
        "param",
        "return",
        "raise",
        "deprecated",
        "example",
        "option",
        "yieldparam",
        "yieldreturn",
    ];
    let mut v: Vec<String> = tags
        .iter()
        .filter(|t| !MAPPED.contains(&t.tag.as_deref().unwrap_or("")))
        .map(|t| {
            norm(&format!(
                "@{} {}",
                t.tag.as_deref().unwrap_or(""),
                t.text.as_deref().unwrap_or("")
            ))
        })
        .collect();
    v.dedup();
    v
}

fn examples(tags: &[Tag]) -> Option<Value> {
    let ex: Vec<Value> = tags
        .iter()
        .filter(|t| t.tag.as_deref() == Some("example"))
        .map(|t| json!({"name": t.name, "text": t.text}))
        .collect();
    (!ex.is_empty()).then_some(Value::Array(ex))
}

fn push_unique(v: &mut Vec<Supertype>, relation: &str, ty: TypeRef) {
    let key = ty
        .target
        .clone()
        .unwrap_or_else(|| strip_abs(&ty.text).to_string());
    if !v.iter().any(|s| {
        s.relation == relation
            && s.ty
                .target
                .clone()
                .unwrap_or_else(|| strip_abs(&s.ty.text).to_string())
                == key
    }) {
        v.push(Supertype {
            relation: relation.into(),
            ty,
        });
    }
}

/// Adds `val` under `key`; a second distinct value turns the entry into a list.
fn put(ext: &mut BTreeMap<String, Value>, key: &str, val: Value) {
    match ext.get_mut(key) {
        None => {
            ext.insert(key.into(), val);
        }
        Some(Value::Array(a)) if a.first().is_some_and(|f| f.is_array()) || !val.is_array() => {
            if !a.contains(&val) {
                a.push(val);
            }
        }
        Some(cur) => {
            if *cur != val {
                let old = cur.take();
                *cur = json!([old, val]);
            }
        }
    }
}

/// Stores the raw YARD method fields that have no model slot.
fn yard_method_ext(ext: &mut BTreeMap<String, Value>, m: &YMethod) {
    if let Some(v) = &m.scope {
        put(ext, "scope", json!(v));
    }
    if let Some(v) = &m.visibility {
        put(ext, "visibility", json!(v));
    }
    if let Some(v) = &m.path {
        put(ext, "path", json!(v));
    }
    if let Some(v) = &m.file {
        put(ext, "file", json!(v));
    }
    if let Some(v) = m.line {
        put(ext, "line", json!(v));
    }
    if m.dynamic == Some(true) {
        put(ext, "dynamic", json!(true));
    }
    if m.explicit == Some(true) {
        put(ext, "explicit", json!(true));
    }
    if m.attr {
        put(ext, "attr", json!(true));
    }
    if !m.params.is_empty() {
        let raw: Vec<Value> = m
            .params
            .iter()
            .map(|p| json!({"name": p.name, "default": p.default}))
            .collect();
        put(ext, "params", json!(raw));
    }
    if !m.tags.is_empty() {
        put(ext, "tags", json!(m.tags));
    }
}

/// Stores the raw RBS member fields that have no model slot.
fn rbs_member_ext(ext: &mut BTreeMap<String, Value>, m: &RMember) {
    put(ext, "member", json!(m.member));
    if let Some(v) = &m.kind {
        put(ext, "kind", json!(v));
    }
    if let Some(v) = &m.visibility {
        put(ext, "rbs_visibility", json!(v));
    }
    if let Some(v) = &m.ty {
        put(ext, "rbs_type", json!(v));
    }
    for o in &m.overloads {
        put(ext, "overloads", json!(o));
    }
}

struct MAcc<'a> {
    owner: String,
    name: String,
    stat: bool,
    yard: Option<&'a YMethod>,
    rbs: Vec<&'a RMember>,
}

#[derive(Default)]
struct AAcc<'a> {
    owner: String,
    name: String,
    stat: bool,
    read: bool,
    write: bool,
    methods: Vec<&'a YMethod>,
    rbs: Vec<&'a RMember>,
    extra: BTreeMap<String, Value>,
}

fn find_tag<'a>(tags: &'a [Tag], tag: &str, name: Option<&str>) -> Option<&'a Tag> {
    tags.iter().find(|t| {
        t.tag.as_deref() == Some(tag)
            && name.is_none_or(|n| {
                t.name.as_deref().map(|x| x.trim_start_matches(['*', '&'])) == Some(n)
            })
    })
}

fn yard_type_of(tags: &[Tag], tag: &str, name: Option<&str>) -> Option<String> {
    let t = find_tag(tags, tag, name)?;
    let ty = t.types.as_ref().filter(|v| !v.is_empty())?;
    Some(yard_types(ty))
}

fn build_signature(
    ctx: &Ctx,
    owner: &str,
    id: &str,
    yard: Option<&YMethod>,
    rbs: &[&RMember],
    ctor: bool,
    un: &mut Vec<Unresolved>,
) -> (Option<Signature>, Vec<TypeParam>) {
    let overloads: Vec<&String> = rbs.iter().flat_map(|m| m.overloads.iter()).collect();
    let mut parsed = None;
    if let Some(first) = overloads.first() {
        parsed = parse_method_type(first, ctx, owner);
        if parsed.is_none() {
            un.push(Unresolved {
                symbol: Some(id.into()),
                reason: format!("unparsable RBS method type: {first}"),
            });
        }
    }
    let mtv: Vec<String> = parsed
        .as_ref()
        .map(|p| p.tparams.iter().map(|t| t.name.clone()).collect())
        .unwrap_or_default();
    let yp = yard.map(|y| y.params.as_slice()).unwrap_or(&[]);
    let ytags: &[Tag] = yard.map(|y| y.tags.as_slice()).unwrap_or(&[]);
    // YARD params classified: (stripped name, kind, default)
    let ycls: Vec<(String, ParamKind, Option<String>)> = yp
        .iter()
        .map(|p| {
            let n = p.name.as_str();
            if let Some(x) = n.strip_prefix('&') {
                (x.to_string(), ParamKind::Block, None)
            } else if let Some(x) = n.strip_prefix("**") {
                (x.to_string(), ParamKind::KeywordVariadic, None)
            } else if let Some(x) = n.strip_prefix('*') {
                (x.to_string(), ParamKind::Variadic, None)
            } else if let Some(x) = n.strip_suffix(':') {
                (x.to_string(), ParamKind::KeywordOnly, p.default.clone())
            } else {
                (n.to_string(), ParamKind::Positional, p.default.clone())
            }
        })
        .collect();
    let throws: Vec<TypeRef> = ytags
        .iter()
        .filter(|t| t.tag.as_deref() == Some("raise"))
        .flat_map(|t| t.types.clone().unwrap_or_default())
        .map(|t| ctx.ty(&yard_types(&[t]), owner))
        .collect();

    if let Some(p) = parsed {
        let positional_names: Vec<&(String, ParamKind, Option<String>)> = ycls
            .iter()
            .filter(|c| matches!(c.1, ParamKind::Positional | ParamKind::Variadic))
            .collect();
        let mut pos_idx = 0;
        let mut params = vec![];
        for (i, pp) in p.params.iter().enumerate() {
            let is_pos = matches!(pp.kind, ParamKind::Positional | ParamKind::Variadic);
            let ypos = if is_pos {
                pos_idx += 1;
                positional_names.get(pos_idx - 1).copied()
            } else {
                None
            };
            let name = pp
                .name
                .clone()
                .or_else(|| ypos.map(|c| c.0.clone()))
                .unwrap_or_else(|| format!("_{i}"));
            let default = ycls
                .iter()
                .find(|c| c.0 == name && c.1 == pp.kind)
                .and_then(|c| c.2.clone());
            params.push(Param {
                name,
                kind: pp.kind,
                ty: Some(ctx.ty_in(&pp.ty, owner, &mtv)),
                optional: pp.optional,
                default,
            });
        }
        let yblock = ycls.iter().find(|c| c.1 == ParamKind::Block);
        if p.block.is_some() || yblock.is_some() {
            let (opt, ty) = match &p.block {
                Some((o, t)) => (*o, Some(ctx.ty_in(t, owner, &mtv))),
                None => (true, None),
            };
            params.push(Param {
                name: yblock.map_or("block".to_string(), |b| b.0.clone()),
                kind: ParamKind::Block,
                ty,
                optional: opt,
                default: None,
            });
        }
        let sig = Signature {
            params,
            returns: Some(ctx.ty_in(&p.ret, owner, &mtv)),
            throws,
        };
        return (Some(sig), p.tparams);
    }

    if yard.is_none() {
        return (None, vec![]);
    }
    let params = ycls
        .iter()
        .map(|(n, k, d)| {
            let ty = if *k == ParamKind::Block {
                None
            } else {
                yard_type_of(ytags, "param", Some(n)).map(|t| ctx.ty(&t, owner))
            };
            Param {
                name: n.clone(),
                kind: *k,
                ty,
                optional: d.is_some()
                    || matches!(
                        k,
                        ParamKind::Variadic | ParamKind::KeywordVariadic | ParamKind::Block
                    ),
                default: d.clone(),
            }
        })
        .collect();
    let returns = if ctor {
        None
    } else {
        yard_type_of(ytags, "return", None).map(|t| ctx.ty(&t, owner))
    };
    (
        Some(Signature {
            params,
            returns,
            throws,
        }),
        vec![],
    )
}

/// Converts the emitter output into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let inp: Input = serde_json::from_str(input)?;
    match &inp.format_version {
        Some(v) if v != &json!(1) => bail!("unsupported ruby format_version {v}"),
        _ => {}
    }
    let raw: Value = serde_json::from_str(input)?;
    if raw.get("yard").is_none() && raw.get("rbs").is_none() {
        bail!("ruby input has neither `yard` nor `rbs`");
    }
    let tool = format!(
        "yard+rbs (yard {}, rbs {})",
        inp.yard_version.as_deref().unwrap_or("?"),
        inp.rbs_version.as_deref().unwrap_or("?")
    );
    build(inp, tool, vec![])
}

/// Merges the YARD objects and RBS declarations of `inp` into a snapshot whose source is `tool`.
/// `notes` are the facts the input carries about itself, kept as unresolved entries.
fn build(inp: Input, tool: String, notes: Vec<Unresolved>) -> Result<Snapshot> {
    let mut un: Vec<Unresolved> = notes;
    let html = inp.html;
    let yards: Vec<&YObj> = inp
        .yard
        .iter()
        .filter(|o| {
            o.path.is_some()
                && !noisy(
                    o.file.as_deref().unwrap_or(""),
                    o.path.as_deref().unwrap_or(""),
                )
        })
        .collect();
    let mut rdecls: Vec<&RDecl> = vec![];
    for d in &inp.rbs {
        if let Some(e) = &d.error {
            un.push(Unresolved {
                symbol: None,
                reason: format!(
                    "RBS parse error in {}: {e}",
                    d.file.as_deref().unwrap_or("?")
                ),
            });
        } else if d.name.is_some()
            && !noisy(
                d.file.as_deref().unwrap_or(""),
                d.name.as_deref().unwrap_or(""),
            )
        {
            rdecls.push(d);
        }
    }

    // Known type ids and package root.
    let mut known = BTreeSet::new();
    for o in &yards {
        known.insert(strip_abs(o.path.as_deref().unwrap()).to_string());
    }
    for d in &rdecls {
        if matches!(
            d.kind.as_deref(),
            Some("class" | "module" | "interface" | "type_alias")
        ) {
            known.insert(strip_abs(d.name.as_deref().unwrap()).to_string());
        }
    }
    let roots: BTreeSet<&str> = known.iter().filter_map(|k| k.split("::").next()).collect();
    let root = (roots.len() == 1).then(|| roots.iter().next().unwrap().to_string());
    let mut class_tparams: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for d in &rdecls {
        if !d.type_params.is_empty() {
            let names = d.type_params.iter().map(|p| split_tparam(p).1).collect();
            class_tparams.insert(strip_abs(d.name.as_deref().unwrap()).to_string(), names);
        }
    }
    let ctx = Ctx {
        known,
        root: root.clone(),
        class_tparams,
    };

    let mut syms: BTreeMap<String, Symbol> = BTreeMap::new();
    let mut macc: BTreeMap<String, MAcc> = BTreeMap::new();
    let mut aacc: BTreeMap<String, AAcc> = BTreeMap::new();
    let mut aliases: Vec<(String, String, String)> = vec![];
    let sep = |stat: bool| if stat { "." } else { "#" };

    fn ns_symbol<'a>(
        syms: &'a mut BTreeMap<String, Symbol>,
        id: &str,
        kind: Kind,
    ) -> &'a mut Symbol {
        let name = id.rsplit("::").next().unwrap_or(id).to_string();
        let s = syms
            .entry(id.to_string())
            .or_insert_with(|| Symbol::new(id, kind, name));
        s.visibility = Visibility::Public;
        s
    }

    // ---- YARD namespaces
    for o in &yards {
        let id = strip_abs(o.path.as_deref().unwrap()).to_string();
        let kind = if o.kind.as_deref() == Some("module") {
            Kind::Mixin
        } else {
            Kind::Class
        };
        let doc = o.docstring.clone().unwrap_or_default();
        let s = ns_symbol(&mut syms, &id, kind);
        s.kind = kind;
        s.docs = s.docs.take().or_else(|| clean_doc(&doc));
        s.internal |= is_internal(&doc, &o.tags);
        s.deprecated = s.deprecated.take().or_else(|| deprecation(false, &o.tags));
        for a in tag_annotations(&o.tags) {
            if !s.annotations.contains(&a) {
                s.annotations.push(a);
            }
        }
        if let Some(e) = examples(&o.tags) {
            s.ext.insert("examples".into(), e);
        }
        if let Some(k) = &o.kind {
            s.ext.insert("kind".into(), json!(k));
        }
        if let Some(sc) = &o.superclass {
            s.ext.insert("superclass".into(), json!(sc));
        }
        if !o.tags.is_empty() {
            s.ext.insert("tags".into(), json!(o.tags));
        }
        if let Some(f) = &o.file {
            s.ext.entry("file".into()).or_insert(json!(f));
        }
        if let Some(l) = o.line {
            s.ext.entry("line".into()).or_insert(json!(l));
        }
        if let Some(sc) = o
            .superclass
            .as_deref()
            .filter(|s| *s != "Object" && !s.is_empty())
        {
            push_unique(&mut s.supertypes, "extends", ctx.ty(sc, &id));
        }
        for (rel, list) in [
            ("includes", &o.includes),
            ("extends", &o.extends),
            ("prepends", &o.prepends),
        ] {
            for m in list {
                push_unique(&mut s.supertypes, rel, ctx.ty(m, &id));
            }
        }
        for c in &o.constants {
            let cid = format!("{id}::{}", c.name);
            let mut cs = Symbol::new(&cid, Kind::Constant, &c.name);
            cs.visibility = vis(c.visibility.as_deref());
            if let Some(v) = &c.visibility {
                cs.ext.insert("visibility".into(), json!(v));
            }
            cs.value = c.value.clone();
            let cd = c.docstring.clone().unwrap_or_default();
            cs.docs = clean_doc(&cd);
            cs.internal = cd.contains(":nodoc:");
            syms.insert(cid, cs);
        }
        for a in &o.attributes {
            let stat = a.scope.as_deref() == Some("class");
            let key = format!("{id}{}{}", sep(stat), a.name);
            let e = aacc.entry(key).or_default();
            e.owner = id.clone();
            e.name = a.name.clone();
            e.stat = stat;
            e.read |= a.read;
            e.write |= a.write;
            if let Some(sc) = &a.scope {
                put(&mut e.extra, "scope", json!(sc));
            }
            if a.read {
                put(&mut e.extra, "read", json!(true));
            }
            if a.write {
                put(&mut e.extra, "write", json!(true));
            }
        }
        for m in &o.methods {
            let stat = m.scope.as_deref() == Some("class");
            if m.attr {
                let base = m.name.trim_end_matches('=').to_string();
                let key = format!("{id}{}{base}", sep(stat));
                let e = aacc.entry(key).or_default();
                e.owner = id.clone();
                e.name = base;
                e.stat = stat;
                if m.name.ends_with('=') {
                    e.write = true
                } else {
                    e.read = true
                }
                e.methods.push(m);
                continue;
            }
            let key = format!("{id}{}{}", sep(stat), m.name);
            let e = macc.entry(key).or_insert(MAcc {
                owner: id.clone(),
                name: m.name.clone(),
                stat,
                yard: None,
                rbs: vec![],
            });
            e.yard = Some(m);
            if let Some(old) = &m.alias_of {
                aliases.push((id.clone(), m.name.clone(), old.clone()));
            }
        }
    }

    // ---- RBS
    for d in &rdecls {
        let id = strip_abs(d.name.as_deref().unwrap()).to_string();
        match d.kind.as_deref() {
            Some("constant") => {
                let owner = id.rsplit_once("::").map_or("", |x| x.0).to_string();
                let name = id.rsplit("::").next().unwrap().to_string();
                let s = syms.entry(id.clone()).or_insert_with(|| {
                    let mut s = Symbol::new(&id, Kind::Constant, &name);
                    s.visibility = Visibility::Public;
                    s
                });
                if let Some(t) = &d.ty {
                    s.ty = Some(ctx.ty(t, &owner));
                    s.ext.insert("rbs_type".into(), json!(t));
                }
                s.ext.insert("rbs_kind".into(), json!("constant"));
            }
            Some("type_alias") => {
                let owner = id.rsplit_once("::").map_or("", |x| x.0).to_string();
                let name = id.rsplit("::").next().unwrap().to_string();
                let mut s = Symbol::new(&id, Kind::TypeAlias, &name);
                s.visibility = Visibility::Public;
                s.ty = d.ty.as_deref().map(|t| ctx.ty(t, &owner));
                if let Some(t) = &d.ty {
                    s.ext.insert("rbs_type".into(), json!(t));
                }
                s.ext.insert("rbs_kind".into(), json!("type_alias"));
                syms.insert(id, s);
            }
            Some("interface") => {
                let s = ns_symbol(&mut syms, &id, Kind::Interface);
                s.ext.insert("rbs_kind".into(), json!("interface"));
            }
            Some("class" | "module") => {
                let kind = if d.kind.as_deref() == Some("module") {
                    Kind::Mixin
                } else {
                    Kind::Class
                };
                let s = ns_symbol(&mut syms, &id, kind);
                if let Some(k) = &d.kind {
                    s.ext.insert("rbs_kind".into(), json!(k));
                }
                if let Some(sc) = d.superclass.as_deref() {
                    push_unique(&mut s.supertypes, "extends", ctx.ty(sc, &id));
                    s.ext.insert("rbs_superclass".into(), json!(sc));
                }
                for p in &d.type_params {
                    if !s.type_params.iter().any(|t| &t.name == p) {
                        s.type_params.push(TypeParam {
                            name: p.clone(),
                            bounds: vec![],
                            variance: None,
                            default: None,
                        });
                    }
                }
                if let Some(f) = &d.file {
                    s.ext.entry("rbs_file".into()).or_insert(json!(f));
                }
                for m in &d.members {
                    let name = m.name.clone().unwrap_or_default();
                    match m.member.as_str() {
                        "include" | "extend" | "prepend" => {
                            rbs_member_ext(&mut s.ext, m);
                            let rel = format!("{}s", m.member);
                            push_unique(&mut s.supertypes, &rel, ctx.ty(&name, &id));
                        }
                        "method" => {
                            let stat = m.kind.as_deref() == Some("singleton");
                            let key = format!("{id}{}{name}", sep(stat));
                            let e = macc.entry(key).or_insert(MAcc {
                                owner: id.clone(),
                                name,
                                stat,
                                yard: None,
                                rbs: vec![],
                            });
                            e.rbs.push(m);
                        }
                        "attrreader" | "attrwriter" | "attraccessor" => {
                            let key = format!("{id}#{name}");
                            let e = aacc.entry(key).or_default();
                            e.owner = id.clone();
                            e.name = name;
                            e.read |= m.member != "attrwriter";
                            e.write |= m.member != "attrreader";
                            e.rbs.push(m);
                        }
                        "alias" => {
                            rbs_member_ext(&mut s.ext, m);
                            aliases.push((id.clone(), name, m.old.clone().unwrap_or_default()))
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    // ---- methods
    for (id, a) in &macc {
        let ctor = a.name == "initialize" && !a.stat;
        let kind = if ctor {
            Kind::Constructor
        } else {
            Kind::Method
        };
        let mut s = Symbol::new(id, kind, &a.name);
        s.parent = Some(a.owner.clone());
        if a.stat {
            s.modifiers.push("static".into());
        }
        let yv = a.yard.and_then(|y| y.visibility.as_deref());
        let rv = a.rbs.first().and_then(|r| r.visibility.as_deref());
        s.visibility = match (yv, rv) {
            (Some(y), r) => {
                if let Some(r) = r
                    && r != y
                {
                    s.ext
                        .insert("visibility_conflict".into(), json!({"yard": y, "rbs": r}));
                }
                vis(Some(y))
            }
            (None, r) => vis(r),
        };
        // The JSON names every method's visibility, so a missing one is public there. A HTML page
        // states visibility only on the member's summary entry or heading; without either it is
        // unknown, not public.
        if s.visibility == Visibility::Unknown && !html {
            s.visibility = Visibility::Public;
        }
        let (sig, tps) = build_signature(&ctx, &a.owner, id, a.yard, &a.rbs, ctor, &mut un);
        s.signature = sig;
        s.type_params = tps;
        let ov: Vec<&String> = a.rbs.iter().flat_map(|m| m.overloads.iter()).collect();
        if ov.len() > 1 {
            s.ext.insert("rbs_overloads".into(), json!(ov));
        }
        for m in &a.rbs {
            rbs_member_ext(&mut s.ext, m);
        }
        if let Some(y) = a.yard {
            yard_method_ext(&mut s.ext, y);
            let doc = y.docstring.clone().unwrap_or_default();
            s.docs = clean_doc(&doc);
            s.internal = is_internal(&doc, &y.tags);
            s.deprecated = deprecation(y.deprecated, &y.tags);
            s.annotations = tag_annotations(&y.tags);
            if let Some(e) = examples(&y.tags) {
                s.ext.insert("examples".into(), e);
            }
            if let Some(f) = &y.file {
                s.ext.insert("file".into(), json!(f));
            }
            if let Some(l) = y.line {
                s.ext.insert("line".into(), json!(l));
            }
        }
        if s.deprecated.is_none() && a.rbs.iter().any(|m| m.deprecated) {
            s.deprecated = deprecation(true, &[]);
        }
        syms.insert(id.clone(), s);
    }

    // ---- attributes
    for (id, a) in &aacc {
        let mut s = Symbol::new(id, Kind::Property, &a.name);
        s.parent = Some(a.owner.clone());
        if a.stat {
            s.modifiers.push("static".into());
        }
        if a.read && !a.write {
            s.modifiers.push("readonly".into());
        } else if a.write && !a.read {
            s.modifiers.push("writeonly".into());
        }
        let yv = a.methods.iter().find_map(|m| m.visibility.as_deref());
        let rv = a.rbs.iter().find_map(|m| m.visibility.as_deref());
        s.visibility = vis(yv.or(rv).or(Some("public")));
        let reader = a.methods.iter().find(|m| !m.name.ends_with('='));
        let writer = a.methods.iter().find(|m| m.name.ends_with('='));
        let ty = a
            .rbs
            .iter()
            .find_map(|m| m.ty.clone())
            .or_else(|| reader.and_then(|m| yard_type_of(&m.tags, "return", None)))
            .or_else(|| writer.and_then(|m| yard_type_of(&m.tags, "param", None)));
        s.ty = ty.map(|t| ctx.ty(&t, &a.owner));
        for (k, v) in &a.extra {
            put(&mut s.ext, k, v.clone());
        }
        for m in &a.rbs {
            rbs_member_ext(&mut s.ext, m);
        }
        for m in &a.methods {
            yard_method_ext(&mut s.ext, m);
        }
        for m in reader.into_iter().chain(writer) {
            let doc = m.docstring.clone().unwrap_or_default();
            s.docs = s.docs.take().or_else(|| clean_doc(&doc));
            s.internal |= is_internal(&doc, &m.tags);
            s.deprecated = s
                .deprecated
                .take()
                .or_else(|| deprecation(m.deprecated, &m.tags));
            if let (Some(f), false) = (&m.file, s.ext.contains_key("file")) {
                s.ext.insert("file".into(), json!(f));
            }
        }
        if a.rbs.iter().any(|m| m.deprecated) && s.deprecated.is_none() {
            s.deprecated = deprecation(true, &[]);
        }
        syms.insert(id.clone(), s);
    }

    // ---- aliases
    for (owner, new, old) in aliases {
        let id = format!("{owner}#{new}");
        let old_id = format!("{owner}#{old}");
        if syms.contains_key(&id)
            && macc
                .get(&id)
                .is_some_and(|m| m.yard.is_some() || !m.rbs.is_empty())
        {
            if let Some(s) = syms.get_mut(&id) {
                s.ext.insert("alias_of".into(), json!(old));
            }
            continue;
        }
        let mut s = match syms.get(&old_id) {
            Some(o) => {
                let mut c = o.clone();
                c.id = id.clone();
                c.name = new.clone();
                c
            }
            None => {
                un.push(Unresolved {
                    symbol: Some(id.clone()),
                    reason: format!("alias target {old} not found"),
                });
                let mut c = Symbol::new(&id, Kind::Method, &new);
                c.parent = Some(owner.clone());
                c.visibility = Visibility::Public;
                c
            }
        };
        s.ext.insert("alias_of".into(), json!(old));
        syms.insert(id, s);
    }

    // ---- parents of namespaces, internal propagation
    let ns_ids: BTreeSet<String> = syms
        .values()
        .filter(|s| matches!(s.kind, Kind::Class | Kind::Mixin | Kind::Interface))
        .map(|s| s.id.clone())
        .collect();
    for s in syms.values_mut() {
        let nested = matches!(
            s.kind,
            Kind::Class | Kind::Mixin | Kind::Interface | Kind::Constant | Kind::TypeAlias
        );
        if nested && s.parent.is_none() {
            let mut cur = s.id.as_str();
            while let Some((p, _)) = cur.rsplit_once("::") {
                if ns_ids.contains(p) {
                    s.parent = Some(p.to_string());
                    break;
                }
                cur = p;
            }
        }
    }
    let internal: BTreeSet<String> = syms
        .values()
        .filter(|s| s.internal)
        .map(|s| s.id.clone())
        .collect();
    let parents: BTreeMap<String, Option<String>> = syms
        .iter()
        .map(|(k, s)| (k.clone(), s.parent.clone()))
        .collect();
    for s in syms.values_mut() {
        let mut p = s.parent.clone();
        while let Some(pid) = p {
            if internal.contains(&pid) {
                s.internal = true;
                break;
            }
            p = parents.get(&pid).cloned().flatten();
        }
    }

    let mut symbols: Vec<Symbol> = syms.into_values().collect();
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    if inp.html {
        // What the HTML lacks, per symbol: RBS types and signatures, and the class line.
        for s in &mut symbols {
            let lacks: &[&str] = match s.kind {
                Kind::Class | Kind::Mixin => &["line", "rbs_declaration"],
                Kind::Constant => &["rbs_type"],
                Kind::Method | Kind::Constructor | Kind::Property => {
                    &["rbs_signature", "rbs_overloads"]
                }
                _ => &[],
            };
            if !lacks.is_empty() {
                s.ext.insert("html_lacks".into(), json!(lacks));
            }
        }
    }
    un.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "ruby".into(),
        package: root.unwrap_or_default(),
        source: SourceInfo {
            tool,
            tool_version: inp.yard_version.clone(),
            format_version: inp.format_version.as_ref().map(|v| v.to_string()),
        },
        symbols,
        unresolved: un,
    })
}

// ---------------------------------------------------------------- YARD HTML input

/// Converts the pages `yard doc` writes (default template, YARD 0.9.x) into the same [`Input`] the
/// emitter's JSON gives, then merges it with [`build`]. One page per class or module; the index,
/// file and method-list pages are skipped. Overloads, RBS-only types and the class line are not in
/// the pages, so `ext["html_lacks"]` says what each symbol is missing.
///
/// Read from the pages: the heading and its parameter list (`*rest`, `**opts`, `&blk`, `k:`,
/// defaults), the `Inherits`, `Includes`, `Extends` and `Defined in` fields, constants with their
/// values, attributes (`readonly`/`writeonly` from the heading), visibility from the summary
/// entry, the docstring as plain text, and the `@param`, `@return`, `@raise`, `@example`, `@see`,
/// `@deprecated`, `@note` and `@api private` tags. Aliases come from "Also known as". Other tags
/// are not read. `yard doc` shows public members only unless run with `--protected --private`.
mod html {
    use super::*;
    use anyhow::anyhow;
    use scraper::{ElementRef, Html, Selector, node::Node};

    fn sel(s: &str) -> Selector {
        Selector::parse(s).expect("static selector")
    }

    fn has_class(e: &ElementRef, c: &str) -> bool {
        e.value()
            .attr("class")
            .is_some_and(|v| v.split_whitespace().any(|x| x == c))
    }

    fn kids(e: ElementRef) -> Vec<ElementRef> {
        e.children().filter_map(ElementRef::wrap).collect()
    }

    fn kid<'a>(e: ElementRef<'a>, class: &str) -> Option<ElementRef<'a>> {
        kids(e).into_iter().find(|c| has_class(c, class))
    }

    fn text(e: ElementRef) -> String {
        norm(&e.text().collect::<String>())
    }

    /// Text of `e`, leaving out the subtrees of elements with one of the `skip` classes.
    fn text_skipping(e: ElementRef, skip: &[&str]) -> String {
        fn walk(e: ElementRef, skip: &[&str], out: &mut String) {
            for c in e.children() {
                match c.value() {
                    Node::Text(t) => out.push_str(t),
                    Node::Element(_) => {
                        if let Some(el) = ElementRef::wrap(c)
                            && !skip.iter().any(|s| has_class(&el, s))
                        {
                            walk(el, skip, out);
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut out = String::new();
        walk(e, skip, &mut out);
        norm(&out)
    }

    /// The docstring as plain text. Notes are left out (see [`notes`]); paragraphs are separated
    /// by blank lines and code blocks keep their line breaks.
    fn doc_text(e: ElementRef) -> Option<String> {
        fn flush(paras: &mut Vec<String>, cur: &mut String) {
            let t = norm(cur);
            if !t.is_empty() {
                paras.push(t);
            }
            cur.clear();
        }
        fn flow(e: ElementRef, paras: &mut Vec<String>, cur: &mut String) {
            for c in e.children() {
                match c.value() {
                    Node::Text(t) => cur.push_str(t),
                    Node::Element(_) => {
                        let Some(el) = ElementRef::wrap(c) else {
                            continue;
                        };
                        if has_class(&el, "note") {
                            continue;
                        }
                        match el.value().name() {
                            "pre" => {
                                flush(paras, cur);
                                let code = el.text().collect::<String>();
                                let code = code.trim_matches('\n').trim_end();
                                if !code.is_empty() {
                                    paras.push(code.to_string());
                                }
                            }
                            "p" | "div" | "ul" | "ol" | "li" | "table" => {
                                flush(paras, cur);
                                flow(el, paras, cur);
                                flush(paras, cur);
                            }
                            "br" => cur.push(' '),
                            _ => flow(el, paras, cur),
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut paras = vec![];
        let mut cur = String::new();
        flow(e, &mut paras, &mut cur);
        flush(&mut paras, &mut cur);
        (!paras.is_empty()).then(|| paras.join("\n\n"))
    }

    /// Tags that YARD shows as notes in a docstring: deprecation, the private API marker, `@note`.
    fn notes(doc: ElementRef) -> Vec<Tag> {
        let inline = |n: ElementRef| {
            n.select(&sel(".inline"))
                .next()
                .map(text)
                .filter(|s| !s.is_empty())
        };
        let mut out = vec![];
        for n in doc.select(&sel(".note")) {
            if has_class(&n, "deprecated") {
                out.push(Tag {
                    tag: Some("deprecated".into()),
                    text: inline(n),
                    ..Default::default()
                });
            } else if has_class(&n, "private") {
                out.push(Tag {
                    tag: Some("api".into()),
                    text: Some("private".into()),
                    ..Default::default()
                });
            } else if has_class(&n, "notetag") {
                out.push(Tag {
                    tag: Some("note".into()),
                    text: inline(n),
                    ..Default::default()
                });
            }
        }
        out
    }

    /// One item of a tag list: its name, its types (one `<tt>` each) and its description.
    fn tag_item(tag: &str, li: ElementRef) -> Tag {
        let types: Vec<String> = li.select(&sel(".type tt")).map(text).collect();
        let desc = if tag == "see" {
            Some(text(li))
        } else {
            kid(li, "inline").map(text)
        };
        Tag {
            tag: Some(tag.into()),
            name: kid(li, "name").map(text),
            types: (!types.is_empty()).then_some(types),
            text: desc.filter(|s| !s.is_empty()),
        }
    }

    /// The tag sections of a `div.tags`: parameters, returns, raises, see-also and examples.
    fn tag_sections(section: ElementRef) -> Vec<Tag> {
        let mut out = vec![];
        for c in kids(section) {
            if has_class(&c, "examples") {
                out.extend(c.select(&sel("pre")).map(|pre| Tag {
                    tag: Some("example".into()),
                    text: Some(pre.text().collect::<String>().trim().to_string()),
                    ..Default::default()
                }));
                continue;
            }
            let tag = ["param", "return", "raise", "see"]
                .into_iter()
                .find(|t| has_class(&c, t));
            if let (Some(tag), "ul") = (tag, c.value().name()) {
                out.extend(kids(c).into_iter().map(|li| tag_item(tag, li)));
            }
        }
        out
    }

    fn is_word(s: &str) -> bool {
        !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_')
    }

    /// One entry of a heading's parameter list, in YARD's spelling: `*rest`, `**opts`, `&blk`,
    /// `times:` (keyword, with its default) and `loud` (with its default).
    fn yparam(p: &str) -> YParam {
        let p = p.trim();
        if p.starts_with(['&', '*']) {
            return YParam {
                name: p.to_string(),
                default: None,
            };
        }
        if let Some((left, right)) = p.split_once('=')
            && is_word(left.trim())
        {
            return YParam {
                name: left.trim().to_string(),
                default: Some(right.trim().to_string()),
            };
        }
        if let Some((left, right)) = p.split_once(':')
            && is_word(left.trim())
        {
            let right = right.trim();
            return YParam {
                name: format!("{}:", left.trim()),
                default: (!right.is_empty()).then(|| right.to_string()),
            };
        }
        YParam {
            name: p.to_string(),
            default: None,
        }
    }

    /// The parameters of a heading: `rest` is what follows the name, `(a, b = 1)  ⇒ Type`.
    fn heading_params(rest: &str) -> Vec<YParam> {
        let rest = rest.trim_start();
        if !rest.starts_with('(') {
            return vec![];
        }
        let Some(close) = matching(rest, 0) else {
            return vec![];
        };
        split_top(&rest[1..close], ',')
            .iter()
            .map(|p| yparam(p))
            .collect()
    }

    /// File and line from `# File 'lib/x.rb', line 12`.
    fn source_at(table: ElementRef) -> (Option<String>, Option<u64>) {
        let info = table
            .select(&sel(".info.file"))
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_default();
        let file = info
            .split_once("File '")
            .and_then(|(_, r)| r.split_once('\''))
            .map(|(f, _)| f.to_string());
        let line = info
            .rsplit_once("line ")
            .and_then(|(_, n)| n.trim().parse::<u64>().ok());
        (file, line)
    }

    /// The `dd` of a field in the box at the top of a page (`Inherits:`, `Defined in:`, ...).
    fn field<'a>(content: ElementRef<'a>, label: &str) -> Option<ElementRef<'a>> {
        for dl in content.select(&sel("dl")) {
            let items = kids(dl);
            for (i, dt) in items.iter().enumerate() {
                if dt.value().name() == "dt" && text(*dt) == label {
                    return items.get(i + 1).copied();
                }
            }
        }
        None
    }

    /// Names listed in a field: its links, else its comma-separated text.
    fn names(dd: ElementRef) -> Vec<String> {
        let links: Vec<String> = dd.select(&sel(".object_link")).map(text).collect();
        if links.is_empty() {
            text(dd)
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect()
        } else {
            links
        }
    }

    /// Summary entries by heading anchor: the visibility class the entry carries (none when it
    /// carries no visibility class), and whether the member is deprecated.
    fn summary(content: ElementRef) -> BTreeMap<String, (Option<&'static str>, bool)> {
        let mut out = BTreeMap::new();
        for li in content.select(&sel("ul.summary > li")) {
            let Some(href) = li
                .select(&sel("a"))
                .next()
                .and_then(|a| a.value().attr("href"))
            else {
                continue;
            };
            let vis = ["public", "protected", "private"]
                .into_iter()
                .find(|v| has_class(&li, v));
            out.insert(
                href.trim_start_matches('#').to_string(),
                (vis, has_class(&li, "deprecated")),
            );
        }
        out
    }

    /// `(kind, name)` when the page documents a class or a module.
    fn page(doc: &Html) -> Option<(&'static str, String)> {
        let h1 = doc.select(&sel("#content h1")).next()?;
        let title = text_skipping(h1, &["note"]);
        let (kind, name) = if let Some(n) = title.strip_prefix("Class: ") {
            ("class", n)
        } else if let Some(n) = title.strip_prefix("Module: ") {
            ("module", n)
        } else {
            return None;
        };
        let name = name.trim();
        (!name.is_empty() && !name.contains(' ')).then(|| (kind, name.to_string()))
    }

    fn read_page(doc: &Html, kind: &str, name: &str) -> Result<YObj> {
        let Some(content) = doc.select(&sel("#content")).next() else {
            bail!("{name}: no content element");
        };
        let vis_of = summary(content);
        let mut methods: Vec<YMethod> = vec![];
        let mut attributes: Vec<YAttr> = vec![];

        for d in content.select(&sel(".method_details")) {
            let Some(h3) = kid(d, "signature") else {
                continue;
            };
            let Some(strong) = h3.select(&sel("strong")).next() else {
                continue;
            };
            let id = h3.value().attr("id").unwrap_or("").to_string();
            let member = text(strong);
            let stat = id.ends_with("-class_method");
            let scope = if stat { "class" } else { "instance" };
            let sep = if stat { "." } else { "#" };
            let attr = d
                .parent()
                .and_then(ElementRef::wrap)
                .and_then(|p| p.value().attr("id"))
                .is_some_and(|i| i.ends_with("attr_details"));
            let heading = text_skipping(h3, &["aliases", "extras", "note", "deprecated"]);
            let rest = heading
                .trim_start_matches(['#', '.'])
                .strip_prefix(member.as_str())
                .unwrap_or("")
                .to_string();
            let extras = h3
                .select(&sel("span.extras"))
                .next()
                .map(text)
                .unwrap_or_default();
            let has = |w: &str| extras.split(|c: char| !c.is_alphanumeric()).any(|x| x == w);
            // The summary entry states the visibility; a heading note (`private`, `protected`)
            // is the fallback. Neither means the page does not say, so it stays unknown.
            let (listed_vis, listed_deprecated) = match vis_of.get(&id) {
                Some((v, dep)) => (*v, *dep),
                None => (None, false),
            };
            let vis: Option<String> = listed_vis.map(str::to_string).or_else(|| {
                ["private", "protected"]
                    .into_iter()
                    .find(|w| has(w))
                    .map(str::to_string)
            });
            let docstring = kid(d, "docstring");
            let doc = docstring.and_then(doc_text);
            let mut tags = kid(d, "tags").map(tag_sections).unwrap_or_default();
            if let Some(ds) = docstring {
                tags.extend(notes(ds));
            }
            let deprecated =
                listed_deprecated || tags.iter().any(|t| t.tag.as_deref() == Some("deprecated"));
            let (file, line) = kid(d, "source_code").map(source_at).unwrap_or((None, None));

            if attr {
                // A writer is listed once as `name=`; an accessor once as `name`, without extras.
                let writer_entry = member.ends_with('=');
                let base = member.trim_end_matches('=').to_string();
                let read = !writer_entry && !has("writeonly");
                let write = writer_entry || !has("readonly");
                attributes.push(YAttr {
                    scope: Some(scope.into()),
                    name: base.clone(),
                    read,
                    write,
                });
                for (on, n) in [(read, base.clone()), (write, format!("{base}="))] {
                    if on {
                        methods.push(YMethod {
                            path: Some(format!("{name}{sep}{n}")),
                            name: n,
                            scope: Some(scope.into()),
                            visibility: vis.clone(),
                            file: file.clone(),
                            line,
                            attr: true,
                            explicit: Some(true),
                            deprecated,
                            docstring: doc.clone(),
                            tags: tags.clone(),
                            ..Default::default()
                        });
                    }
                }
                continue;
            }

            let m = YMethod {
                path: Some(format!("{name}{sep}{member}")),
                name: member.clone(),
                scope: Some(scope.into()),
                visibility: vis.clone(),
                file,
                line,
                params: heading_params(&rest),
                explicit: Some(true),
                deprecated,
                docstring: doc,
                tags,
                ..Default::default()
            };
            for alias in h3.select(&sel(".aliases span[id]")).map(text) {
                methods.push(YMethod {
                    name: alias,
                    alias_of: Some(member.clone()),
                    ..m.clone()
                });
            }
            methods.push(m);
        }

        let mut constants = vec![];
        for dl in content.select(&sel("dl.constants")) {
            let mut pending: Option<YConst> = None;
            for c in kids(dl) {
                match c.value().name() {
                    "dt" => {
                        pending = c
                            .value()
                            .attr("id")
                            .and_then(|id| id.strip_suffix("-constant"))
                            .map(|n| YConst {
                                name: n.to_string(),
                                value: None,
                                visibility: Some("public".into()),
                                docstring: c.select(&sel(".docstring")).next().and_then(doc_text),
                            });
                    }
                    "dd" => {
                        if let Some(mut k) = pending.take() {
                            k.value = c.select(&sel("pre")).next().map(text);
                            constants.push(k);
                        }
                    }
                    _ => {}
                }
            }
        }

        let overview = kids(content)
            .into_iter()
            .find(|c| has_class(c, "docstring"));
        let mut tags = kids(content)
            .into_iter()
            .find(|c| has_class(c, "tags"))
            .map(tag_sections)
            .unwrap_or_default();
        if let Some(ds) = overview {
            tags.extend(notes(ds));
        }
        let superclass = match (kind, field(content, "Inherits:")) {
            ("class", Some(dd)) => dd.select(&sel(".inheritName")).next().map(text),
            _ => None,
        };
        Ok(YObj {
            kind: Some(kind.into()),
            path: Some(name.into()),
            file: field(content, "Defined in:").and_then(|dd| {
                dd.text()
                    .flat_map(str::lines)
                    .map(str::trim)
                    .find(|l| !l.is_empty())
                    .map(String::from)
            }),
            line: None,
            superclass,
            includes: field(content, "Includes:").map(names).unwrap_or_default(),
            extends: field(content, "Extends:").map(names).unwrap_or_default(),
            prepends: vec![],
            docstring: overview.and_then(doc_text),
            tags,
            constants,
            methods,
            attributes,
        })
    }

    /// The input the pages describe. Pages that are not class or module pages are skipped.
    pub fn read(pages: &[&str]) -> Result<(Input, Option<String>)> {
        if pages.is_empty() {
            bail!("no YARD HTML pages given");
        }
        let mut objs = vec![];
        let mut version = None;
        for p in pages {
            let doc = Html::parse_document(p);
            if version.is_none() {
                version = doc
                    .select(&sel("title"))
                    .next()
                    .map(text)
                    .and_then(|t| t.split("YARD ").nth(1).map(str::to_string))
                    .and_then(|v| v.split_whitespace().next().map(str::to_string));
            }
            if let Some((kind, name)) = page(&doc) {
                objs.push(read_page(&doc, kind, &name)?);
            }
        }
        if objs.is_empty() {
            return Err(anyhow!(
                "no YARD class or module pages among the inputs (pass the directory yard doc wrote)"
            ));
        }
        let input = Input {
            format_version: Some(json!(1)),
            yard_version: version.clone(),
            rbs_version: None,
            yard: objs,
            rbs: vec![],
            html: true,
        };
        Ok((input, version))
    }
}

/// Reads YARD's HTML pages (`yard doc`, default template) and merges them as [`adapt`] does the
/// JSON. The notes say what HTML lacks for the whole input.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let (inp, version) = html::read(pages)?;
    let tool = format!("yard html (yard {})", version.as_deref().unwrap_or("?"));
    let notes = vec![
        Unresolved {
            symbol: None,
            reason: "YARD HTML carries no RBS: signatures, RBS-only types and overloads are absent, so types come from @param and @return tags".into(),
        },
        Unresolved {
            symbol: None,
            reason: "yard doc lists public members unless run with --protected --private; a member's visibility is read from its summary entry, and a member with neither a summary entry nor a heading note is unknown; YARD marks no constant visibility, so constants are read as public".into(),
        },
    ];
    build(inp, tool, notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../../languages/ruby/fixtures/samples/api.json");

    // `yard doc` (YARD 0.9.45, default template) over a small lib: Rich and Util in one file, and
    // Outer::Inner built with `--protected --private` (for visibility, aliases and writers).
    const RICH: &str = include_str!("../../../languages/ruby/fixtures/samples/yard-html/Rich.html");
    const UTIL: &str = include_str!("../../../languages/ruby/fixtures/samples/yard-html/Util.html");
    const INNER: &str =
        include_str!("../../../languages/ruby/fixtures/samples/yard-html/Outer/Inner.html");

    fn html_snap() -> Snapshot {
        adapt_html(&[RICH, UTIL]).unwrap()
    }

    #[test]
    fn html_reads_namespaces_with_their_fields_and_notes() {
        let s = html_snap();
        assert_eq!(s.source.tool, "yard html (yard 0.9.45)");
        assert_eq!(s.source.tool_version.as_deref(), Some("0.9.45"));
        let rich = sym(&s, "Rich");
        assert_eq!(rich.kind, Kind::Class);
        assert_eq!(rich.docs.as_deref(), Some("A rich class."));
        assert_eq!(
            rich.deprecated.as_ref().and_then(|d| d.message.as_deref()),
            Some("Use Other instead.")
        );
        assert!(
            rich.supertypes
                .iter()
                .any(|t| t.relation == "extends" && t.ty.text == "Base")
        );
        assert!(
            rich.supertypes
                .iter()
                .any(|t| t.relation == "includes" && t.ty.text == "Util")
        );
        assert_eq!(rich.ext["file"], json!("lib/rich.rb"));
        assert_eq!(sym(&s, "Util").kind, Kind::Mixin);
        assert_eq!(
            sym(&s, "Rich::MAX").value.as_deref(),
            Some("10"),
            "constant value"
        );
        assert_eq!(sym(&s, "Rich::MAX").docs.as_deref(), Some("The limit."));
    }

    #[test]
    fn html_method_signature_comes_from_heading_and_tags() {
        let s = html_snap();
        let g = sym(&s, "Rich#greet");
        assert_eq!(g.kind, Kind::Method);
        assert_eq!(g.docs.as_deref(), Some("Greets someone."));
        assert!(g.ext.contains_key("examples"));
        assert_eq!(g.ext["line"], json!(30));
        let sig = g.signature.as_ref().expect("signature");
        let p = |n: &str| sig.params.iter().find(|p| p.name == n).unwrap();
        assert_eq!(p("who").ty.as_ref().unwrap().text, "String");
        assert_eq!(p("loud").default.as_deref(), Some("false"));
        assert!(p("loud").optional);
        assert_eq!(p("times").default.as_deref(), Some("3"));
        assert_eq!(p("times").kind, ParamKind::KeywordOnly);
        assert_eq!(p("rest").kind, ParamKind::Variadic);
        assert_eq!(p("opts").kind, ParamKind::KeywordVariadic);
        assert_eq!(p("blk").kind, ParamKind::Block);
        assert_eq!(sig.returns.as_ref().unwrap().text, "String");
        let throws: Vec<&str> = sig.throws.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(throws, ["ArgumentError"]);
    }

    #[test]
    fn html_singleton_methods_attributes_and_internal_marks() {
        let s = html_snap();
        assert!(
            sym(&s, "Util.tool")
                .modifiers
                .contains(&"static".to_string())
        );
        assert_eq!(
            sym(&s, "Util.tool").docs.as_deref(),
            Some("Helper in a module.")
        );
        assert_eq!(sym(&s, "Rich#name").modifiers, vec!["readonly".to_string()]);
        assert!(sym(&s, "Rich#size").modifiers.is_empty(), "accessor");
        assert!(sym(&s, "Rich#internal_thing").internal, "@api private");
    }

    #[test]
    fn html_lists_what_the_pages_lack() {
        let s = html_snap();
        assert_eq!(
            sym(&s, "Rich").ext["html_lacks"],
            json!(["line", "rbs_declaration"])
        );
        assert_eq!(
            sym(&s, "Rich#greet").ext["html_lacks"],
            json!(["rbs_signature", "rbs_overloads"])
        );
        assert_eq!(sym(&s, "Rich::MAX").ext["html_lacks"], json!(["rbs_type"]));
        assert!(s.unresolved.iter().any(|u| u.reason.contains("no RBS")));
        assert!(
            s.unresolved
                .iter()
                .any(|u| u.reason.contains("--protected --private"))
        );
    }

    #[test]
    fn html_reads_visibility_aliases_writers_and_see_tags() {
        let s = adapt_html(&[INNER]).unwrap();
        assert_eq!(
            sym(&s, "Outer::Inner#guard").visibility,
            Visibility::Protected
        );
        assert_eq!(sym(&s, "Outer::Inner#hide").visibility, Visibility::Private);
        assert_eq!(sym(&s, "Outer::Inner#fresh").visibility, Visibility::Public);
        assert_eq!(
            sym(&s, "Outer::Inner#stale").ext["alias_of"],
            json!("fresh")
        );
        assert_eq!(
            sym(&s, "Outer::Inner#wonly").modifiers,
            vec!["writeonly".to_string()]
        );
        assert!(
            sym(&s, "Outer::Inner.registry")
                .modifiers
                .contains(&"static".to_string())
        );
        assert!(sym(&s, "Outer::Inner#old").deprecated.is_some());
        let old = sym(&s, "Outer::Inner#old").signature.as_ref().unwrap();
        assert_eq!(old.params[1].default.as_deref(), Some("[1, 2]"));
        assert_eq!(old.params[2].name, "c");
        assert_eq!(old.params[2].default.as_deref(), Some("{x: 1}"));
        assert_eq!(
            sym(&s, "Outer::Inner").annotations,
            vec!["@see Other".to_string(), "@note Careful".to_string()]
        );
        let build = sym(&s, "Outer::Inner.build").signature.as_ref().unwrap();
        assert!(build.returns.as_ref().unwrap().text.contains("Array"));
    }

    #[test]
    fn html_visibility_is_read_from_the_page_not_from_absence() {
        // `a` is listed public, `b` protected, `c` has a summary entry with no visibility class and
        // no heading note, `d` has no summary entry and a `private` note in its heading.
        const Z: &str = r##"<html><head><title>Class: Z (YARD 0.9.45)</title></head><body><div id="content">
<h1>Class: Z</h1>
<ul class="summary">
<li class="public "><span class="summary_signature"><a href="#a-instance_method">#a</a></span></li>
<li class="protected "><span class="summary_signature"><a href="#b-instance_method">#b</a></span></li>
<li><span class="summary_signature"><a href="#c-instance_method">#c</a></span></li>
</ul>
<div id="instance_method_details" class="method_details_list">
<div class="method_details"><h3 class="signature" id="a-instance_method"><strong>a</strong></h3></div>
<div class="method_details"><h3 class="signature" id="b-instance_method"><strong>b</strong></h3></div>
<div class="method_details"><h3 class="signature" id="c-instance_method"><strong>c</strong></h3></div>
<div class="method_details"><h3 class="signature" id="d-instance_method"><strong>d</strong> <span class="extras">private</span></h3></div>
</div>
</div></body></html>"##;
        let s = adapt_html(&[Z]).unwrap();
        assert_eq!(sym(&s, "Z#a").visibility, Visibility::Public);
        assert_eq!(sym(&s, "Z#b").visibility, Visibility::Protected);
        assert_eq!(sym(&s, "Z#c").visibility, Visibility::Unknown);
        assert_eq!(sym(&s, "Z#d").visibility, Visibility::Private);
    }

    #[test]
    fn html_input_is_detected_and_needs_class_pages() {
        let s = crate::adapters::adapt("ruby", RICH).unwrap();
        assert!(s.source.tool.starts_with("yard html"));
        let e = adapt_html(&["<html><head><title>Index</title></head><body><div id=\"content\"><h1>Index</h1></div></body></html>"]).unwrap_err();
        assert!(
            e.to_string().contains("no YARD class or module pages"),
            "{e}"
        );
        assert!(adapt_html(&[]).is_err());
        // The JSON path keeps its own tool label.
        let json = crate::adapters::adapt("ruby", SAMPLE).unwrap();
        assert!(json.source.tool.starts_with("yard+rbs"));
    }

    fn sym<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
    }

    #[test]
    fn sample_counts_and_determinism() {
        let a = adapt(SAMPLE).unwrap();
        assert_eq!(a, adapt(SAMPLE).unwrap());
        assert_eq!(a.package, "Zitadel");
        assert_eq!(a.language, "ruby");
        let n = |k: Kind| a.symbols.iter().filter(|s| s.kind == k).count();
        assert_eq!(
            (a.symbols.len(), n(Kind::Method), n(Kind::Property)),
            (80, 31, 35)
        );
        assert!(a.symbols.windows(2).all(|w| w[0].id < w[1].id));
        assert!(a.unresolved.is_empty(), "{:?}", a.unresolved);
        assert_eq!(n(Kind::Class), 7);
        assert_eq!(n(Kind::Constant), 1);
    }

    #[test]
    fn merged_constructor_with_yard_and_rbs() {
        let a = adapt(SAMPLE).unwrap();
        let c = sym(
            &a,
            "Zitadel::Client::Auth::ZitadelAccessTokenAuthenticator#initialize",
        );
        assert_eq!(c.kind, Kind::Constructor);
        let sig = c.signature.as_ref().unwrap();
        let kinds: Vec<_> = sig
            .params
            .iter()
            .map(|p| {
                (
                    p.name.as_str(),
                    p.kind,
                    p.ty.as_ref().unwrap().text.as_str(),
                )
            })
            .collect();
        assert_eq!(
            kinds,
            vec![
                ("host", ParamKind::KeywordOnly, "String"),
                ("token", ParamKind::KeywordOnly, "String")
            ]
        );
        assert_eq!(sig.returns.as_ref().unwrap().text, "void");
    }

    #[test]
    fn optional_params_and_names_from_yard() {
        let a = adapt(SAMPLE).unwrap();
        let c = sym(&a, "Zitadel::Client::Api::SessionServiceApi#initialize");
        let p = &c.signature.as_ref().unwrap().params;
        assert_eq!(p.len(), 3);
        assert!(
            p.iter()
                .all(|x| x.optional && x.kind == ParamKind::Positional)
        );
        let t = p[0].ty.as_ref().unwrap();
        assert_eq!(t.text, "::Zitadel::Client::ApiClient?");
        assert_eq!(t.nullable, Some(true));
        assert_eq!(t.origin, Origin::Internal);
        assert_eq!(t.target.as_deref(), Some("Zitadel::Client::ApiClient"));
        assert_eq!(p[0].name, "api_client");
    }

    #[test]
    fn variadic_keyword_and_union() {
        let a = adapt(SAMPLE).unwrap();
        let m = sym(
            &a,
            "Zitadel::Client::Auth::OAuthAuthenticatorBuilder#scopes",
        );
        let p = &m.signature.as_ref().unwrap().params[0];
        assert_eq!(
            (p.name.as_str(), p.kind),
            ("auth_scopes", ParamKind::Variadic)
        );
        assert_eq!(
            m.signature.as_ref().unwrap().returns.as_ref().unwrap().text,
            "self"
        );
        assert_eq!(
            m.signature.as_ref().unwrap().throws[0].text,
            "ArgumentError"
        );
        let r = sym(&a, "Zitadel::Client::ApiClient#send_request");
        let ps = &r.signature.as_ref().unwrap().params;
        assert_eq!(ps[0].ty.as_ref().unwrap().text, "Symbol | String");
        assert_eq!(ps[0].ty.as_ref().unwrap().origin, Origin::Builtin);
        let k = ps.last().unwrap();
        assert_eq!(
            (k.name.as_str(), k.kind, k.optional),
            ("no_redirect", ParamKind::KeywordOnly, true)
        );
    }

    #[test]
    fn visibility_static_and_supertypes() {
        let a = adapt(SAMPLE).unwrap();
        let m = sym(&a, "Zitadel::Client::Errors::ApiError.parse_error_body");
        assert_eq!(m.visibility, Visibility::Private);
        assert!(m.modifiers.contains(&"static".to_string()));
        let f = sym(&a, "Zitadel::Client::Errors::ApiError.from_response");
        assert_eq!(f.visibility, Visibility::Public);
        let c = sym(&a, "Zitadel::Client::Errors::ApiError");
        assert_eq!(c.supertypes[0].relation, "extends");
        assert!(c.supertypes[0].ty.text.contains("ZitadelError"));
        assert_eq!(c.supertypes[0].ty.origin, Origin::Internal);
        let b = sym(&a, "Zitadel::Client::Api::BetaSessionServiceApi");
        assert_eq!(b.supertypes[0].ty.text, "BaseApi");
    }

    #[test]
    fn property_and_constant() {
        let a = adapt(SAMPLE).unwrap();
        let p = sym(&a, "Zitadel::Client::Errors::ApiError#response_headers");
        assert_eq!(p.kind, Kind::Property);
        assert!(p.modifiers.contains(&"readonly".to_string()));
        let t = p.ty.as_ref().unwrap();
        assert_eq!(t.text, "Hash[String, String]?");
        assert_eq!(t.args.len(), 2);
        assert_eq!(t.nullable, Some(true));
        let c = sym(
            &a,
            "Zitadel::Client::Auth::OAuthAuthenticatorBuilder::DEFAULT_SCOPE",
        );
        assert_eq!(c.kind, Kind::Constant);
        assert_eq!(c.ty.as_ref().unwrap().text, "String");
        assert!(c.value.as_ref().unwrap().starts_with("'openid"));
        assert!(c.docs.is_some());
        assert_eq!(
            c.parent.as_deref(),
            Some("Zitadel::Client::Auth::OAuthAuthenticatorBuilder")
        );
    }

    #[test]
    fn deprecated_internal_overloads_alias_and_yard_only() {
        let j = r#"{"format_version":1,"yard":[{"kind":"module","path":"M","file":"lib/m.rb","docstring":"hidden :nodoc:","methods":[
          {"name":"old","scope":"instance","visibility":"public","params":[{"name":"a","default":"1"},{"name":"k:","default":null},{"name":"*r","default":null},{"name":"&b","default":null}],
           "deprecated":true,"docstring":"Old.","tags":[{"tag":"deprecated","text":"use new"},{"tag":"param","name":"a","types":["Boolean"],"text":""},{"tag":"return","types":["Array<String>","nil"],"text":""},{"tag":"since","text":"1.2"}]}]},
          {"kind":"class","path":"M::C","file":"spec/c.rb"}],
          "rbs":[{"kind":"module","name":"M","file":"sig/m.rbs","members":[
            {"member":"method","name":"two","kind":"instance","visibility":"public","overloads":["[T < Object] (T x) { (T) -> void } -> T","() -> void"],"deprecated":true},
            {"member":"alias","name":"deux","old":"two"}]},{"file":"sig/bad.rbs","error":"boom"}]}"#;
        let a = adapt(j).unwrap();
        assert!(a.symbols.iter().all(|s| s.id != "M::C"));
        assert!(sym(&a, "M").internal && sym(&a, "M#old").internal);
        let o = sym(&a, "M#old");
        assert_eq!(
            o.deprecated.as_ref().unwrap().message.as_deref(),
            Some("use new")
        );
        assert_eq!(o.annotations, vec!["@since 1.2"]);
        let sig = o.signature.as_ref().unwrap();
        assert_eq!(sig.params[0].default.as_deref(), Some("1"));
        assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "bool");
        assert_eq!(sig.params[1].kind, ParamKind::KeywordOnly);
        assert!(!sig.params[1].optional);
        assert_eq!(sig.params[2].kind, ParamKind::Variadic);
        assert_eq!(sig.params[3].kind, ParamKind::Block);
        assert_eq!(sig.returns.as_ref().unwrap().text, "Array[String] | nil");
        let t = sym(&a, "M#two");
        assert!(t.deprecated.is_some());
        assert_eq!(t.type_params[0].name, "T");
        assert_eq!(t.ext["rbs_overloads"].as_array().unwrap().len(), 2);
        let sg = t.signature.as_ref().unwrap();
        assert_eq!(sg.params[1].kind, ParamKind::Block);
        assert_eq!(sg.params[1].ty.as_ref().unwrap().text, "^(T) -> void");
        assert_eq!(sym(&a, "M#deux").ext["alias_of"], "two");
        assert_eq!(a.unresolved.len(), 1);
        assert!(a.unresolved[0].reason.contains("boom"));
    }

    #[test]
    fn type_parameters_in_scope_are_type_param_origin() {
        let j = r#"{"format_version":1,"yard":[],"rbs":[{"kind":"class","name":"Box","file":"sig/box.rbs","type_params":["out T"],"members":[
          {"member":"method","name":"get","kind":"instance","visibility":"public","overloads":["() -> T"]},
          {"member":"method","name":"pair","kind":"instance","visibility":"public","overloads":["[U < Array[T]] (U u, T t) -> Array[T | nil]"]},
          {"member":"method","name":"wrap","kind":"instance","visibility":"public","overloads":["[Elem] (Elem e) -> Box[Elem]"]}]}]}"#;
        let a = adapt(j).unwrap();
        let ret = |m: &str| {
            sym(&a, m)
                .signature
                .as_ref()
                .unwrap()
                .returns
                .clone()
                .unwrap()
        };
        let g = ret("Box#get");
        assert_eq!((g.origin, g.target), (Origin::TypeParam, None));
        let p = sym(&a, "Box#pair");
        let ps = &p.signature.as_ref().unwrap().params;
        assert_eq!(ps[0].ty.as_ref().unwrap().origin, Origin::TypeParam);
        assert_eq!(ps[1].ty.as_ref().unwrap().origin, Origin::TypeParam);
        assert_eq!(p.type_params[0].bounds[0].args[0].origin, Origin::TypeParam);
        let r = ret("Box#pair");
        assert_eq!(r.origin, Origin::Builtin);
        assert_eq!(r.args[0].origin, Origin::TypeParam);
        let w = ret("Box#wrap");
        assert_eq!(w.args[0].origin, Origin::TypeParam);
        assert_eq!(w.target.as_deref(), Some("Box"));
    }

    #[test]
    fn own_package_types_missing_from_dump_are_internal_without_target() {
        let j = r#"{"format_version":1,"yard":[],"rbs":[{"kind":"class","name":"Acme::Api","file":"sig/api.rbs","superclass":"Acme::Base","type_params":[],"members":[
          {"member":"method","name":"send_it","kind":"instance","visibility":"public","overloads":["(Models::Req req, ::Acme::Missing m) -> Models::Res?"]},
          {"member":"method","name":"self_ref","kind":"instance","visibility":"public","overloads":["(Acme::Api other) -> Acme::Api"]}]}]}"#;
        let a = adapt(j).unwrap();
        let sup = &sym(&a, "Acme::Api").supertypes[0].ty;
        assert_eq!(
            (sup.origin, sup.target.as_deref()),
            (Origin::Internal, None)
        );
        let ps = &sym(&a, "Acme::Api#send_it")
            .signature
            .as_ref()
            .unwrap()
            .params;
        let req = ps[0].ty.as_ref().unwrap();
        assert_eq!(
            (req.origin, req.target.as_deref()),
            (Origin::Internal, None)
        );
        let missing = ps[1].ty.as_ref().unwrap();
        assert_eq!(
            (missing.origin, missing.target.as_deref()),
            (Origin::Internal, None)
        );
        let res = sym(&a, "Acme::Api#send_it")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!((res.origin, res.nullable), (Origin::Internal, Some(true)));
        let known = sym(&a, "Acme::Api#self_ref")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!(
            (known.origin, known.target.as_deref()),
            (Origin::Internal, Some("Acme::Api"))
        );
    }

    #[test]
    fn builtin_and_absolute_foreign_types_are_not_internal() {
        let j = r#"{"format_version":1,"yard":[],"rbs":[{"kind":"class","name":"Acme::Client","file":"sig/client.rbs","type_params":[],"members":[
          {"member":"method","name":"run","kind":"instance","visibility":"public","overloads":["(String s, Array[Integer] a, ::Faraday::Error e) -> bool"]}]}]}"#;
        let a = adapt(j).unwrap();
        let ps = &sym(&a, "Acme::Client#run")
            .signature
            .as_ref()
            .unwrap()
            .params;
        assert_eq!(ps[0].ty.as_ref().unwrap().origin, Origin::Builtin);
        let arr = ps[1].ty.as_ref().unwrap();
        assert_eq!(
            (arr.origin, arr.args[0].origin),
            (Origin::Builtin, Origin::Builtin)
        );
        let foreign = ps[2].ty.as_ref().unwrap();
        assert_eq!(
            (foreign.origin, foreign.target.as_deref()),
            (Origin::External, None)
        );
        let ret = sym(&a, "Acme::Client#run")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!(ret.origin, Origin::Builtin);
    }

    const LEAK: &str = include_str!("../../../languages/ruby/fixtures/samples/leakdemo.json");

    #[test]
    fn leak_demo_api_private_type_is_internal() {
        let a = adapt(LEAK).unwrap();
        assert!(a.unresolved.is_empty(), "{:?}", a.unresolved);
        assert!(sym(&a, "DemoLib::Internals").internal);
        let peek = sym(&a, "DemoLib::Client#peek");
        assert_eq!(peek.visibility, Visibility::Public);
        let ret = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(
            (ret.origin, ret.target.as_deref()),
            (Origin::Internal, Some("DemoLib::Internals"))
        );
    }

    #[test]
    fn leak_demo_absolute_dependency_type_is_external() {
        let a = adapt(LEAK).unwrap();
        let ret = sym(&a, "DemoLib::Client#headers")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!(ret.text, "::Dep::Headers");
        assert_eq!(
            (ret.origin, ret.target.as_deref()),
            (Origin::External, None)
        );
        assert!(a.symbols.iter().all(|s| !s.id.starts_with("Dep")));
    }

    #[test]
    fn leak_demo_transport_is_exposed_through_initialize() {
        let a = adapt(LEAK).unwrap();
        assert_eq!(sym(&a, "DemoLib::Transport").kind, Kind::Mixin);
        let ctor = sym(&a, "DemoLib::Client#initialize");
        let p = &ctor.signature.as_ref().unwrap().params[0];
        assert_eq!(
            p.ty.as_ref().unwrap().target.as_deref(),
            Some("DemoLib::Transport")
        );
    }

    #[test]
    fn raw_input_fields_without_model_slot_are_kept_in_ext() {
        let a = adapt(LEAK).unwrap();
        let ns = sym(&a, "DemoLib::Internals");
        assert!(ns.ext.contains_key("kind") && ns.ext.contains_key("tags"));
        let secret = sym(&a, "DemoLib::Internals#secret");
        assert_eq!(secret.ext["dynamic"], true);
        assert_eq!(secret.ext["scope"], "instance");
        let peek = sym(&a, "DemoLib::Client#peek");
        assert_eq!(peek.ext["member"], "method");
        assert!(peek.ext["overloads"].is_string() || peek.ext["overloads"].is_array());
    }

    #[test]
    fn malformed_input_is_an_error() {
        assert!(adapt("not json").is_err());
        assert!(adapt("{}").is_err());
        assert!(adapt(r#"{"format_version":2,"yard":[]}"#).is_err());
        assert!(adapt(r#"{"yard":{"a":1}}"#).is_err());
    }
}
