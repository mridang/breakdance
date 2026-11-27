//! Adapter for the DocFX raw model (`exportRawModel`), the JSON that `docfx` writes for a built
//! assembly: one `*.raw.json` file per type (its members are nested under `children`), one per
//! namespace and a `toc.raw.json`. Pass every file of one run; namespaces and the table of
//! contents are skipped.
//!
//! Decisions:
//! - Ids are built from the CLR names in each `uid`, not from DocFX's display names. Types use
//!   their uid (generic arity as `` `N ``, nested types dot-joined). Members use
//!   `Type#Name(paramTypes)`, `Type#.ctor(...)` for constructors, ``Name``N`` for generic methods
//!   and `->Return` on `op_Implicit`/`op_Explicit`. Positional references in a uid (`` `0 ``,
//!   ``` ``0 ```) become the containing type's or method's own parameter names.
//! - By-reference parameters are prefixed `ref `, `out ` or `in `. The raw model only marks them
//!   with `@`, so the keyword comes from the C# text in `syntax.content`.
//! - The raw model has no structured visibility, modifiers, constant values, default values,
//!   enum underlying types or generic constraints. They are read from the C# declaration in
//!   `syntax.content`, after the attribute lines. A declaration with no access keyword takes the
//!   C# default: `public` for interface and enum members, `internal` for top-level types and
//!   `private` for other members. `ext.default_visibility` records that the default was used.
//! - Visibility is the effective one: a member is never more visible than its containing type,
//!   and a `protected` member of a sealed or static type is reported `internal`. The raw keyword
//!   is kept in `ext.accessibility` when it is not plain `public`.
//! - Nullability: a `?` in the C# text gives annotated. A reference type without `?` under a
//!   `NullableContext(1)` gives not-annotated. Everything else is unknown (`null`). Nullability
//!   nested inside a type argument is not decoded.
//! - Attributes come from the structured `attributes` list. Compiler-only `Nullable`,
//!   `NullableContext` and `CompilerGenerated` attributes are dropped from `annotations`.
//! - `ObsoleteAttribute` gives `deprecated` (`error: true` is `for_removal`).
//!   `EditorBrowsable(Never)` sets `internal`.
//! - Enum members without `= n` count on from the previous value, as C# does
//!   (`ext.implicit_value`).
//! - A delegate's `Invoke` signature goes on the delegate symbol. Its compiler-generated
//!   `BeginInvoke`, `EndInvoke` and constructor are dropped.
//! - DocFX `implements` lists inherited interfaces too, so the list is flattened
//!   (`ext.interfaces_flattened`). The base type is the last non-`System.Object` entry of
//!   `inheritance`, which DocFX lists root first.
//! - The raw model carries no assembly version, target framework or reference list; this is
//!   recorded as one informational `unresolved` entry.
//! - HTML input (`docfx build`, one `api/*.html` page per type, see [`adapt_html`]) is read into
//!   the same node shape and goes through the same code. Each member heading carries the full
//!   uid in `data-uid`, so parameter type ids come from it exactly. Declarations are the rendered
//!   C# text, so modifiers, attributes (with their `NullableContext`) and constraints are read
//!   the same way. HTML has no enum member values (`ext.value_unrendered`), no assembly version,
//!   and no typed attribute arguments: `Obsolete("m", error: true)` is read from its text.

use crate::model::*;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize, Default)]
#[serde(default)]
struct Node {
    uid: String,
    #[serde(rename = "type")]
    kind: String,
    parent: Value,
    namespace: Value,
    syntax: Option<Syntax>,
    children: Vec<Node>,
    attributes: Vec<RawAttr>,
    inheritance: Vec<Value>,
    implements: Vec<Value>,
    assemblies: Vec<String>,
    summary: Option<String>,
    #[serde(rename = "isExtensionMethod")]
    is_extension_method: bool,
    /// Set for HTML input, which does not render enum member values.
    #[serde(skip)]
    values_unrendered: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Syntax {
    content: Vec<Lang>,
    parameters: Vec<RawParam>,
    #[serde(rename = "return")]
    ret: Option<RawReturn>,
    #[serde(rename = "typeParameters")]
    type_params: Vec<TpId>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct Lang {
    lang: String,
    value: String,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct RawParam {
    id: String,
    #[serde(rename = "type")]
    ty: Option<TypeObj>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawReturn {
    #[serde(rename = "type")]
    ty: Option<TypeObj>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct TypeObj {
    uid: String,
    #[serde(rename = "fullName")]
    full_name: Vec<Lang>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TpId {
    id: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawAttr {
    #[serde(rename = "type")]
    ty: String,
    arguments: Vec<AttrArg>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct AttrArg {
    value: Value,
}

const VIS: &[&str] = &["public", "protected", "internal", "private"];
const MODS: &[&str] = &[
    "static", "abstract", "virtual", "override", "sealed", "const", "readonly", "new", "extern",
    "partial", "async", "unsafe", "volatile", "required", "file", "ref",
];
/// Common value types, so a missing `?` on them is not read as not-annotated.
const VALUE_TYPES: &[&str] = &[
    "System.Boolean",
    "System.Byte",
    "System.SByte",
    "System.Char",
    "System.Decimal",
    "System.Double",
    "System.Single",
    "System.Int16",
    "System.Int32",
    "System.Int64",
    "System.UInt16",
    "System.UInt32",
    "System.UInt64",
    "System.Int128",
    "System.UInt128",
    "System.IntPtr",
    "System.UIntPtr",
    "System.Half",
    "System.Guid",
    "System.DateTime",
    "System.DateTimeOffset",
    "System.TimeSpan",
    "System.DateOnly",
    "System.TimeOnly",
    "System.ValueTuple",
    "System.Nullable",
    "System.Void",
];

fn csharp(lang: &[Lang]) -> &str {
    lang.iter()
        .find(|l| l.lang == "csharp")
        .map_or("", |l| l.value.as_str())
}

fn content_csharp(syntax: &Option<Syntax>) -> &str {
    syntax.as_ref().map_or("", |s| csharp(&s.content))
}

fn uid_of(v: &Value) -> Option<&str> {
    match v {
        Value::String(s) => Some(s),
        Value::Object(o) => o.get("uid").and_then(Value::as_str),
        _ => None,
    }
}

fn arg_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Skips leading `[...]` attribute groups.
fn skip_attrs(mut s: &str) -> &str {
    loop {
        s = s.trim_start();
        if !s.starts_with('[') {
            return s;
        }
        match close_index(s, '[', ']') {
            Some(e) => s = &s[e..],
            None => return s,
        }
    }
}

/// Byte index just past the `close` that matches the `open` at the start of `s`, skipping
/// string literals.
fn close_index(s: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in s.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        if c == '"' {
            in_str = true;
        } else if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some(i + c.len_utf8());
            }
        }
    }
    None
}

/// Splits on commas outside brackets and string literals.
fn split_args(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for c in s.chars() {
        if in_str {
            cur.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_str = true;
                cur.push(c);
            }
            '<' | '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            '>' | ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// Byte index of the first `=` outside brackets and strings that is not part of a comparison
/// or lambda operator.
fn top_level_eq(s: &str) -> Option<usize> {
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for (k, &(byte, c)) in chars.iter().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            '=' if depth == 0 => {
                let prev = if k > 0 { chars[k - 1].1 } else { ' ' };
                let next = chars.get(k + 1).map_or(' ', |x| x.1);
                if !matches!(prev, '=' | '<' | '>' | '!') && next != '=' && next != '>' {
                    return Some(byte);
                }
            }
            _ => {}
        }
    }
    None
}

/// Modifiers and the access keyword at the front of a declaration, and the text after them.
fn leading(s: &str) -> (Option<String>, Vec<String>, &str) {
    let mut vis = None;
    let mut mods = vec![];
    let mut s = s.trim_start();
    loop {
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        let tok = &s[..end];
        if VIS.contains(&tok) {
            let after = s[end..].trim_start();
            let next_end = after.find(char::is_whitespace).unwrap_or(after.len());
            let next = &after[..next_end];
            if (tok, next) == ("protected", "internal") {
                vis = Some("protected internal".to_string());
                s = after[next_end..].trim_start();
            } else if (tok, next) == ("private", "protected") {
                vis = Some("private protected".to_string());
                s = after[next_end..].trim_start();
            } else {
                vis = Some(tok.to_string());
                s = after;
            }
        } else if MODS.contains(&tok) {
            mods.push(tok.to_string());
            s = s[end..].trim_start();
        } else {
            return (vis, mods, s);
        }
    }
}

fn vis_of(s: &str) -> Visibility {
    match s {
        "public" => Visibility::Public,
        "protected" | "protected internal" => Visibility::Protected,
        "internal" => Visibility::Internal,
        "private" | "private protected" => Visibility::Private,
        _ => Visibility::Unknown,
    }
}

fn rank(v: Visibility) -> u8 {
    match v {
        Visibility::Public => 3,
        Visibility::Protected => 2,
        Visibility::Internal => 1,
        _ => 0,
    }
}

/// Parameter list of a callable declaration, or the bracketed list of an indexer.
fn param_list(rest: &str) -> Option<&str> {
    if let Some(i) = rest.find("this[") {
        let open = i + 4;
        let end = close_index(&rest[open..], '[', ']')?;
        return Some(&rest[open + 1..open + end - 1]);
    }
    let mut angle = 0i32;
    let mut prev_nonspace: Option<char> = None;
    for (i, c) in rest.char_indices() {
        match c {
            '<' => angle += 1,
            '>' => angle -= 1,
            // A `(` that follows a name (or an operator symbol) opens the parameter list; a
            // leading `(` is a tuple return type.
            '(' if angle == 0 && prev_nonspace.is_some_and(|p| p != '(' && p != ',') => {
                let end = close_index(&rest[i..], '(', ')')?;
                return Some(&rest[i + 1..i + end - 1]);
            }
            _ => {}
        }
        if !c.is_whitespace() {
            prev_nonspace = Some(c);
        }
    }
    None
}

#[derive(Default, Clone)]
struct CParam {
    modifier: Option<String>,
    default: Option<String>,
    this: bool,
}

/// One parameter of the C# text: its modifier, receiver flag and default value.
fn c_param(item: &str) -> CParam {
    let mut s = skip_attrs(item).trim();
    let mut p = CParam::default();
    loop {
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        let tok = &s[..end];
        match tok {
            "ref" | "out" | "in" | "params" if p.modifier.is_none() => {
                p.modifier = Some(tok.to_string());
            }
            "this" => p.this = true,
            "scoped" | "readonly" => {}
            _ => break,
        }
        s = s[end..].trim_start();
    }
    if let Some(eq) = top_level_eq(s) {
        p.default = Some(s[eq + 1..].trim().to_string());
    }
    p
}

/// `where T : a, b where U : c` clauses, as (parameter name, constraints).
fn where_clauses(rest: &str) -> Vec<(String, Vec<String>)> {
    let Some(i) = rest.find("where ") else {
        return vec![];
    };
    rest[i + 6..]
        .split(" where ")
        .filter_map(|clause| {
            let (name, bounds) = clause.split_once(':')?;
            let bounds = split_args(bounds)
                .into_iter()
                .filter(|b| !b.is_empty())
                .collect();
            Some((name.trim().to_string(), bounds))
        })
        .collect()
}

/// The `<...>` that directly follows a type name, with its `in`/`out` variance per parameter.
fn type_variance(rest: &str) -> Vec<Option<String>> {
    let after_kw = rest.split_once(' ').map_or("", |(_, r)| r).trim_start();
    let name_len = after_kw
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(after_kw.len());
    let generics = &after_kw[name_len..];
    if !generics.starts_with('<') {
        return vec![];
    }
    let Some(end) = close_index(generics, '<', '>') else {
        return vec![];
    };
    split_args(&generics[1..end - 1])
        .iter()
        .map(|p| {
            if p.starts_with("in ") {
                Some("in".to_string())
            } else if p.starts_with("out ") {
                Some("out".to_string())
            } else {
                None
            }
        })
        .collect()
}

/// The enum's underlying type from `enum Name : byte`, as a CLR name.
fn enum_underlying(rest: &str) -> String {
    let head = rest.split('{').next().unwrap_or(rest);
    let Some((_, under)) = head.split_once(':') else {
        return "System.Int32".into();
    };
    match under.trim() {
        "byte" => "System.Byte",
        "sbyte" => "System.SByte",
        "short" => "System.Int16",
        "ushort" => "System.UInt16",
        "uint" => "System.UInt32",
        "long" => "System.Int64",
        "ulong" => "System.UInt64",
        _ => "System.Int32",
    }
    .into()
}

/// Converts a DocFX uid type reference to CLR text: `{` `}` to `<` `>`, `{T}` to the name `T`,
/// and positional `` `N `` / ``` ``N ``` to the scope's names. The by-ref `@` is dropped.
fn clr_text(uid: &str, tps: &[String], mps: &[String]) -> String {
    let chars: Vec<char> = uid.chars().filter(|c| *c != '@').collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let prev = if i > 0 { chars[i - 1] } else { ' ' };
        if c == '{' && (prev.is_alphanumeric() || matches!(prev, '_' | '.' | '`' | '>')) {
            out.push('<');
        } else if c == '{' {
            // A bare `{name}` is a type parameter reference.
            let end = chars[i..]
                .iter()
                .position(|&x| x == '}')
                .map_or(chars.len(), |p| i + p);
            let name: String = chars[i + 1..end].iter().collect();
            out.push_str(&positional(&name, tps, mps));
            i = end + 1;
            continue;
        } else if c == '}' {
            out.push('>');
        } else if c == '`' && (i == 0 || matches!(prev, '(' | ',' | '<' | '{' | ' ')) {
            let double = chars.get(i + 1) == Some(&'`');
            let start = if double { i + 2 } else { i + 1 };
            let digits: String = chars[start..]
                .iter()
                .take_while(|x| x.is_ascii_digit())
                .collect();
            let pool = if double { mps } else { tps };
            match digits.parse::<usize>().ok().and_then(|n| pool.get(n)) {
                Some(name) => out.push_str(name),
                None => out.extend(&chars[i..start + digits.len()]),
            }
            i = start + digits.len();
            continue;
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

fn positional(name: &str, tps: &[String], mps: &[String]) -> String {
    let (pool, digits) = if let Some(d) = name.strip_prefix("``") {
        (mps, d)
    } else if let Some(d) = name.strip_prefix('`') {
        (tps, d)
    } else {
        return name.to_string();
    };
    digits
        .parse::<usize>()
        .ok()
        .and_then(|n| pool.get(n).cloned())
        .unwrap_or_else(|| name.to_string())
}

struct Ctx<'a> {
    assembly: &'a str,
    known: BTreeSet<&'a str>,
    kinds: BTreeMap<&'a str, &'a str>,
}

impl Ctx<'_> {
    fn origin(&self, base: &str, scope: &[String]) -> (Origin, Option<String>) {
        if scope.iter().any(|g| g == base) {
            return (Origin::TypeParam, None);
        }
        let in_dump = self.known.contains(base);
        let target = in_dump.then(|| base.to_string());
        let origin = if in_dump || base.starts_with(&format!("{}.", self.assembly)) {
            Origin::Internal
        } else if base.starts_with("System.") || base.starts_with("Microsoft.") {
            Origin::Builtin
        } else if base.contains('.') {
            Origin::External
        } else {
            Origin::Unknown
        };
        (origin, target)
    }

    fn parse(&self, text: &str, scope: &[String]) -> TypeRef {
        let text = text.trim();
        if let Some(inner) = text.strip_suffix('?') {
            let i = self.parse(inner, scope);
            return TypeRef {
                text: text.to_string(),
                nullable: Some(true),
                ..i
            };
        }
        if let Some(inner) = text.strip_suffix('*') {
            let mut t = TypeRef::text(text);
            t.origin = Origin::Builtin;
            t.args = vec![self.parse(inner, scope)];
            return t;
        }
        if text.ends_with(']')
            && let Some(open) = text.rfind('[')
            && text[open + 1..text.len() - 1].chars().all(|c| c == ',')
        {
            let mut t = TypeRef::text(text);
            t.origin = Origin::Builtin;
            t.args = vec![self.parse(&text[..open], scope)];
            return t;
        }
        let mut t = TypeRef::text(text);
        let mut base = text.to_string();
        if text.ends_with('>')
            && let Some(lt) = text.find('<')
        {
            let args = split_args(&text[lt + 1..text.len() - 1]);
            base = format!("{}`{}", &text[..lt], args.len());
            t.args = args.iter().map(|a| self.parse(a, scope)).collect();
        }
        let (o, target) = self.origin(&base, scope);
        t.origin = o;
        t.target = target;
        t
    }

    fn is_value_type(&self, t: &TypeRef) -> bool {
        let base = t.text.split(['<', '?', '[', '*']).next().unwrap_or("");
        VALUE_TYPES.contains(&base)
            || t.target
                .as_deref()
                .and_then(|x| self.kinds.get(x))
                .is_some_and(|k| *k == "struct" || *k == "enum")
    }
}

/// Type parameters in scope: the enclosing types' (outermost first), then the declaration's
/// own (`mps`, for generic methods).
#[derive(Clone, Default)]
struct Scope {
    tps: Vec<String>,
    mps: Vec<String>,
}

impl Scope {
    fn names(&self) -> Vec<String> {
        self.tps.iter().chain(&self.mps).cloned().collect()
    }
}

fn names_of(tps: &[TpId]) -> Vec<String> {
    tps.iter().map(|t| t.id.clone()).collect()
}

fn type_ref(c: &Ctx, obj: &TypeObj, scope: &Scope, context: Option<u8>) -> TypeRef {
    let annotated = csharp(&obj.full_name).trim_end().ends_with('?');
    let uid = obj
        .uid
        .strip_prefix("System.Nullable{")
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(&obj.uid);
    let mut text = clr_text(uid, &scope.tps, &scope.mps);
    if annotated {
        text.push('?');
    }
    let mut t = c.parse(&text, &scope.names());
    t.nullable = if annotated {
        Some(true)
    } else if c.is_value_type(&t) || t.origin == Origin::TypeParam {
        None
    } else if context == Some(1) {
        Some(false)
    } else {
        None
    };
    t
}

fn nullable_context(attrs: &[RawAttr]) -> Option<u8> {
    attrs
        .iter()
        .find(|a| a.ty.ends_with("NullableContextAttribute"))
        .and_then(|a| a.arguments.first())
        .and_then(|a| arg_text(&a.value).parse().ok())
}

fn annotation(a: &RawAttr) -> String {
    let args: Vec<String> = a.arguments.iter().map(|x| arg_text(&x.value)).collect();
    if args.is_empty() {
        a.ty.clone()
    } else {
        format!("{}({})", a.ty, args.join(", "))
    }
}

fn is_compiler_noise(a: &RawAttr) -> bool {
    a.ty.starts_with("System.Runtime.CompilerServices.")
        && (a.ty.ends_with("NullableAttribute")
            || a.ty.ends_with("NullableContextAttribute")
            || a.ty.ends_with("CompilerGeneratedAttribute"))
}

fn deprecation(attrs: &[RawAttr]) -> Option<Deprecation> {
    let a = attrs.iter().find(|a| a.ty.ends_with("ObsoleteAttribute"))?;
    let message = a
        .arguments
        .first()
        .map(|x| arg_text(&x.value))
        .filter(|m| !m.is_empty());
    let for_removal = a
        .arguments
        .get(1)
        .is_some_and(|x| arg_text(&x.value).eq_ignore_ascii_case("true"));
    Some(Deprecation {
        message,
        since: None,
        for_removal,
    })
}

fn hidden_from_editor(attrs: &[RawAttr]) -> bool {
    attrs.iter().any(|a| {
        a.ty.ends_with("EditorBrowsableAttribute")
            && a.arguments
                .first()
                .is_some_and(|x| matches!(arg_text(&x.value).as_str(), "1" | "Never"))
    })
}

/// Member name from its uid: the part after the owner, without the parameter list or the
/// generic arity, with constructors as `.ctor`.
fn member_name(uid: &str, owner: &str) -> String {
    let rest = uid
        .strip_prefix(owner)
        .and_then(|r| r.strip_prefix('.'))
        .unwrap_or(uid);
    let head = rest.split('(').next().unwrap_or(rest);
    match head {
        "#ctor" => ".ctor".into(),
        other => other.split('`').next().unwrap_or(other).to_string(),
    }
}

fn param_id(modifier: &Option<String>, ty: &str) -> String {
    match modifier.as_deref() {
        Some(m @ ("ref" | "out" | "in")) => format!("{m} {ty}"),
        _ => ty.to_string(),
    }
}

/// Parameters of a callable, with by-ref keywords and defaults taken from the C# text.
struct Callable {
    params: Vec<Param>,
    ids: Vec<String>,
    in_params: Vec<String>,
    param_ext: Vec<Value>,
    matched: bool,
}

fn callable(c: &Ctx, node: &Node, scope: &Scope, context: Option<u8>) -> Callable {
    let raw: Vec<RawParam> = node
        .syntax
        .as_ref()
        .map(|s| s.parameters.clone())
        .unwrap_or_default();
    let (_, _, rest) = leading(skip_attrs(content_csharp(&node.syntax)));
    let cps: Vec<CParam> = param_list(rest)
        .map(|inner| split_args(inner).iter().map(|i| c_param(i)).collect())
        .unwrap_or_default();
    let matched = cps.len() == raw.len();
    let mut out = Callable {
        params: vec![],
        ids: vec![],
        in_params: vec![],
        param_ext: vec![],
        matched,
    };
    for (i, p) in raw.iter().enumerate() {
        let cp = if matched {
            cps[i].clone()
        } else {
            CParam::default()
        };
        let ty = p.ty.as_ref().map(|t| type_ref(c, t, scope, context));
        let ty_clr =
            p.ty.as_ref()
                .map(|t| clr_text(&t.uid, &scope.tps, &scope.mps))
                .unwrap_or_default();
        out.ids.push(param_id(&cp.modifier, &ty_clr));
        if cp.modifier.as_deref() == Some("in") {
            out.in_params.push(p.id.clone());
        }
        let kind = match cp.modifier.as_deref() {
            Some("ref" | "in") => ParamKind::ByRef,
            Some("out") => ParamKind::Out,
            Some("params") => ParamKind::Variadic,
            _ => ParamKind::Positional,
        };
        out.param_ext.push(json!({
            "name": p.id,
            "modifier": cp.modifier,
            "this": cp.this,
            "nullable": ty.as_ref().and_then(|t| t.nullable),
        }));
        out.params.push(Param {
            name: p.id.clone(),
            kind,
            ty,
            optional: cp.default.is_some(),
            default: cp.default,
        });
    }
    out
}

/// Convert the DocFX raw model files of one run into a [`Snapshot`].
pub fn adapt_many(inputs: &[&str]) -> Result<Snapshot> {
    if inputs.is_empty() {
        bail!("no DocFX raw model input given");
    }
    let mut types: Vec<Node> = vec![];
    let mut unresolved = vec![];
    for (i, text) in inputs.iter().enumerate() {
        let node: Node = serde_json::from_str(text)
            .with_context(|| format!("invalid DocFX raw model JSON (input {i})"))?;
        match node.kind.as_str() {
            "class" | "struct" | "interface" | "enum" | "delegate" => types.push(node),
            "namespace" | "" => {}
            other => unresolved.push(Unresolved {
                symbol: Some(node.uid.clone()),
                reason: format!("unknown DocFX type kind {other:?}, skipped"),
            }),
        }
    }
    if types.is_empty() {
        bail!("no types in the DocFX raw model input");
    }
    unresolved.push(Unresolved {
        symbol: None,
        reason: "DocFX raw model has no assembly version, target framework or reference list"
            .into(),
    });
    build(
        types,
        unresolved,
        ("docfx (exportRawModel)", "docfx-raw-model"),
        false,
    )
}

/// Builds the snapshot from declarations read from JSON or HTML. `source` is the tool and the
/// format version; `html` marks every symbol with `ext.source`.
fn build(
    types: Vec<Node>,
    mut unresolved: Vec<Unresolved>,
    source: (&str, &str),
    html: bool,
) -> Result<Snapshot> {
    let package = types
        .iter()
        .find_map(|t| t.assemblies.first().cloned())
        .unwrap_or_default();

    let by_uid: BTreeMap<&str, &Node> = types.iter().map(|t| (t.uid.as_str(), t)).collect();
    let ctx = Ctx {
        assembly: &package,
        known: by_uid.keys().copied().collect(),
        kinds: types
            .iter()
            .map(|t| (t.uid.as_str(), t.kind.as_str()))
            .collect(),
    };

    let mut symbols: Vec<Symbol> = vec![];
    for t in &types {
        let decl = skip_attrs(content_csharp(&t.syntax));
        let (vis_kw, mods, rest) = leading(decl);
        let parent_type = uid_of(&t.parent).filter(|p| by_uid.contains_key(p));
        let is_record = rest.starts_with("record ");
        let kind = match t.kind.as_str() {
            "class" => Kind::Class,
            "struct" => Kind::Struct,
            "interface" => Kind::Interface,
            "enum" => Kind::Enum,
            _ => Kind::Other,
        };

        // Scope: enclosing types' parameters (outermost first), then this type's own.
        let mut chain: Vec<&str> = vec![];
        let mut p = parent_type;
        while let Some(pu) = p {
            if chain.len() > 32 {
                break;
            }
            chain.push(pu);
            p = by_uid
                .get(pu)
                .and_then(|n| uid_of(&n.parent))
                .filter(|x| by_uid.contains_key(x));
        }
        let mut scope = Scope::default();
        for pu in chain.iter().rev() {
            if let Some(n) = by_uid.get(pu) {
                scope.tps.extend(
                    n.syntax
                        .as_ref()
                        .map(|s| names_of(&s.type_params))
                        .unwrap_or_default(),
                );
            }
        }
        scope.tps.extend(
            t.syntax
                .as_ref()
                .map(|s| names_of(&s.type_params))
                .unwrap_or_default(),
        );
        let context = nullable_context(&t.attributes).or_else(|| {
            parent_type
                .and_then(|p| by_uid.get(p))
                .and_then(|n| nullable_context(&n.attributes))
        });

        let vis_defaulted = vis_kw.is_none();
        let raw_vis = vis_kw.clone().unwrap_or_else(|| {
            if parent_type.is_none() {
                "internal".into()
            } else {
                "private".into()
            }
        });
        let own = vis_of(&raw_vis);
        let tvis = match parent_type {
            Some(pt) => {
                let up = effective_vis(&by_uid, Some(pt), 0);
                if rank(up) < rank(own) { up } else { own }
            }
            None => own,
        };

        let mut s = Symbol::new(t.uid.clone(), kind, strip_arity(&t.uid, parent_type));
        s.parent = parent_type.map(|p| p.to_string());
        s.visibility = tvis;
        s.modifiers = mods.clone();
        s.type_params = type_params(&ctx, t.syntax.as_ref(), rest, &scope, &type_variance(rest));
        if let Some(base) = t
            .inheritance
            .iter()
            .filter_map(uid_of)
            .rfind(|b| !matches!(*b, "System.Object" | "System.ValueType" | "System.Enum"))
        {
            let clr = clr_text(base, &scope.tps, &scope.mps);
            s.supertypes.push(Supertype {
                relation: "extends".into(),
                ty: ctx.parse(&clr, &scope.names()),
            });
        }
        if kind != Kind::Enum {
            let rel = if kind == Kind::Interface {
                "extends"
            } else {
                "implements"
            };
            for i in t.implements.iter().filter_map(uid_of) {
                s.supertypes.push(Supertype {
                    relation: rel.into(),
                    ty: ctx.parse(&clr_text(i, &scope.tps, &scope.mps), &scope.names()),
                });
            }
            if !t.implements.is_empty() {
                s.ext.insert("interfaces_flattened".into(), json!(true));
            }
        }
        s.deprecated = deprecation(&t.attributes);
        s.internal = hidden_from_editor(&t.attributes);
        s.docs = t.summary.clone().filter(|d| !d.is_empty());
        s.annotations = t
            .attributes
            .iter()
            .filter(|a| !is_compiler_noise(a))
            .map(annotation)
            .collect();
        if let Some(ns) = uid_of(&t.namespace) {
            s.ext.insert("namespace".into(), json!(ns));
        }
        if raw_vis != "public" {
            s.ext.insert("accessibility".into(), json!(raw_vis));
        }
        if vis_defaulted {
            s.ext.insert("default_visibility".into(), json!(true));
        }
        s.ext.insert("kind".into(), json!(t.kind));
        s.ext.insert("visibility".into(), json!(raw_vis));
        if is_record {
            s.ext.insert("record".into(), json!(true));
        }
        if let Some(b) = t
            .inheritance
            .iter()
            .filter_map(uid_of)
            .rfind(|b| *b != "System.Object")
        {
            s.ext.insert("baseType".into(), json!(b));
        }
        let ifaces: Vec<&str> = t.implements.iter().filter_map(uid_of).collect();
        if !ifaces.is_empty() {
            s.ext.insert("interfaces".into(), json!(ifaces));
        }
        if kind == Kind::Enum {
            s.ext
                .insert("underlying_type".into(), json!(enum_underlying(rest)));
            if t.attributes.iter().any(|a| a.ty == "System.FlagsAttribute") {
                s.ext.insert("flags".into(), json!(true));
            }
        }
        if t.kind == "delegate" {
            s.ext.insert("delegate".into(), json!(true));
        }
        symbols.push(s);

        if t.kind == "delegate" {
            if let Some(inv) = t
                .children
                .iter()
                .find(|m| member_name(&m.uid, &t.uid) == "Invoke")
            {
                let call = callable(&ctx, inv, &scope, context);
                let returns = inv
                    .syntax
                    .as_ref()
                    .and_then(|sy| sy.ret.as_ref())
                    .and_then(|r| r.ty.as_ref())
                    .filter(|r| r.uid != "System.Void")
                    .map(|r| type_ref(&ctx, r, &scope, context));
                if let Some(last) = symbols.last_mut() {
                    last.signature = Some(Signature {
                        params: call.params,
                        returns,
                        throws: vec![],
                    });
                }
            }
            continue;
        }

        let sealed_or_static =
            mods.iter().any(|m| m == "sealed" || m == "static") || kind == Kind::Struct;
        let mut members = vec![];
        for m in &t.children {
            let name = member_name(&m.uid, &t.uid);
            if name.contains('<') || name.contains('$') || name == ".cctor" {
                continue;
            }
            if let Some(sym) = member_symbol(
                &ctx,
                MemberSite {
                    owner: t,
                    scope: &scope,
                    context,
                    type_vis: tvis,
                    sealed_or_static,
                    type_kind: kind,
                },
                m,
                &mut unresolved,
            ) {
                members.push(sym);
            }
        }
        if kind == Kind::Enum {
            if t.values_unrendered {
                for m in members.iter_mut().filter(|m| m.kind == Kind::EnumCase) {
                    m.ext.insert("value_unrendered".into(), json!(true));
                }
            } else {
                number_enum_cases(&mut members);
            }
        }
        symbols.extend(members);
    }

    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    let mut seen = BTreeSet::new();
    let mut unique = Vec::with_capacity(symbols.len());
    for s in symbols {
        if seen.insert(s.id.clone()) {
            unique.push(s);
        } else {
            unresolved.push(Unresolved {
                symbol: Some(s.id.clone()),
                reason: "duplicate symbol id, later occurrence dropped".into(),
            });
        }
    }
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    if html {
        for s in &mut unique {
            s.ext.insert("source".into(), json!("html"));
        }
    }

    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "dotnet".into(),
        package,
        source: SourceInfo {
            tool: source.0.into(),
            tool_version: None,
            format_version: Some(source.1.into()),
        },
        symbols: unique,
        unresolved,
    })
}

/// Convert DocFX HTML pages (`docfx build`, one page per type under `api/`) into a [`Snapshot`].
/// Namespace pages, the table of contents and the index are skipped. Members come from the
/// sections of each type page, with parameter ids taken from the member's `data-uid`.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    if pages.is_empty() {
        bail!("no DocFX HTML input given");
    }
    let parsed: Vec<html::Page> = pages.iter().filter_map(|p| html::page(p)).collect();
    if parsed.is_empty() {
        bail!("no DocFX type page in the HTML input; pass the api/*.html pages of docfx build");
    }
    let (types, mut unresolved) = html::nodes(&parsed);
    unresolved.push(Unresolved {
        symbol: None,
        reason: "DocFX HTML has no assembly version, target framework or reference list; enum \
                 member values are not rendered (ext.value_unrendered); attribute arguments \
                 are read untyped from the declaration text"
            .into(),
    });
    build(
        types,
        unresolved,
        ("docfx build (HTML)", "docfx-html"),
        true,
    )
}

mod html {
    use super::*;
    use scraper::{ElementRef, Html, Selector};

    /// Link text to uid, for every linked type on the page and the page's own type.
    pub(super) type Links = BTreeMap<String, String>;

    #[derive(Clone, Copy, Default, PartialEq)]
    pub(super) enum Pending {
        #[default]
        Nothing,
        Decl,
        Syntax,
        TypeParams,
        Other,
    }

    /// One member heading (`h4` with `data-uid`), or one enum case row (no uid).
    pub(super) struct Member {
        uid: Option<String>,
        kind: Option<&'static str>,
        decl: String,
        docs: String,
        tparams: Vec<String>,
    }

    /// One DocFX type page.
    pub(super) struct Page {
        uid: String,
        kind: &'static str,
        decl: String,
        docs: String,
        tparams: Vec<String>,
        namespace: String,
        assembly: String,
        /// Base types, root first, without the type itself.
        inherits: Vec<String>,
        implements: Vec<String>,
        members: Vec<Member>,
        links: Links,
    }

    fn sel(s: &str) -> Selector {
        Selector::parse(s).expect("static selector")
    }

    fn all<'a>(e: ElementRef<'a>, s: &str) -> Vec<ElementRef<'a>> {
        let s = sel(s);
        e.select(&s).collect()
    }

    fn first<'a>(e: ElementRef<'a>, s: &str) -> Option<ElementRef<'a>> {
        let s = sel(s);
        e.select(&s).next()
    }

    fn text_of(e: ElementRef) -> String {
        e.text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn raw_text(e: ElementRef) -> String {
        e.text().collect::<String>().trim().to_string()
    }

    fn lang(v: &str) -> Lang {
        Lang {
            lang: "csharp".into(),
            value: v.into(),
        }
    }

    fn nonempty(s: &str) -> Option<String> {
        (!s.is_empty()).then(|| s.to_string())
    }

    fn section_kind(id: &str) -> Option<&'static str> {
        Some(match id {
            "constructors" => "constructor",
            "methods" => "method",
            "properties" => "property",
            "fields" => "field",
            "events" => "event",
            "operators" => "operator",
            _ => return None,
        })
    }

    fn capitalize(s: &str) -> String {
        let mut c = s.chars();
        match c.next() {
            Some(f) => f.to_uppercase().chain(c).collect(),
            None => String::new(),
        }
    }

    /// `Name-2` becomes `Name` with arity `` `2 ``.
    fn split_arity(s: &str) -> (&str, String) {
        if let Some((base, n)) = s.rsplit_once('-')
            && !n.is_empty()
            && n.chars().all(|c| c.is_ascii_digit())
        {
            return (base, format!("`{n}"));
        }
        (s, String::new())
    }

    /// Uid of a link target. Pages in the same folder are named after the uid (generic arity
    /// `` ` `` becomes `-`), so they are exact. Microsoft Learn links are lower case, so the
    /// namespace segments are capitalized and the last segment takes the link text's case.
    fn href_uid(href: &str, text: &str) -> Option<String> {
        let href = href.split('#').next().unwrap_or("");
        if let Some(path) = href.strip_prefix("https://learn.microsoft.com/dotnet/api/") {
            let (stem, arity) = split_arity(path);
            let segs: Vec<&str> = stem.split('.').collect();
            let last = segs.last()?;
            let last = if last.eq_ignore_ascii_case(text) {
                text.to_string()
            } else {
                capitalize(last)
            };
            let mut parts: Vec<String> = segs[..segs.len() - 1]
                .iter()
                .map(|s| capitalize(s))
                .collect();
            parts.push(format!("{last}{arity}"));
            return Some(parts.join("."));
        }
        if href.contains("://") {
            return None;
        }
        let stem = href.strip_suffix(".html")?;
        let (stem, arity) = split_arity(stem);
        Some(format!("{stem}{arity}"))
    }

    fn keyword_uid(k: &str) -> Option<&'static str> {
        Some(match k {
            "bool" => "System.Boolean",
            "byte" => "System.Byte",
            "sbyte" => "System.SByte",
            "char" => "System.Char",
            "decimal" => "System.Decimal",
            "double" => "System.Double",
            "float" => "System.Single",
            "int" => "System.Int32",
            "uint" => "System.UInt32",
            "long" => "System.Int64",
            "ulong" => "System.UInt64",
            "short" => "System.Int16",
            "ushort" => "System.UInt16",
            "nint" => "System.IntPtr",
            "nuint" => "System.UIntPtr",
            "object" | "dynamic" => "System.Object",
            "string" => "System.String",
            "void" => "System.Void",
            _ => return None,
        })
    }

    /// A C# type as displayed (`Dictionary<string, List<int?>>[]`) in the CLR uid form the
    /// JSON path uses (`{}` for type arguments). Nullable markers are dropped here; the caller
    /// keeps the displayed text for annotation. Names not resolved by a link stay as written.
    pub(super) fn to_uid(text: &str, links: &Links, scope: &[String]) -> String {
        let chars: Vec<char> = text.chars().filter(|c| *c != '?').collect();
        let mut p = 0;
        parse_type(&chars, &mut p, links, scope)
    }

    fn skip_ws(c: &[char], p: &mut usize) {
        while c.get(*p).is_some_and(|x| x.is_whitespace()) {
            *p += 1;
        }
    }

    fn parse_type(c: &[char], p: &mut usize, links: &Links, scope: &[String]) -> String {
        skip_ws(c, p);
        let mut out = if c.get(*p) == Some(&'(') {
            *p += 1;
            let items = parse_list(c, p, ')', links, scope);
            if items.len() == 1 {
                items[0].clone()
            } else {
                format!("System.ValueTuple{{{}}}", items.join(","))
            }
        } else {
            let start = *p;
            while c
                .get(*p)
                .is_some_and(|x| x.is_alphanumeric() || matches!(*x, '_' | '.' | '@'))
            {
                *p += 1;
            }
            let ident: String = c[start..*p].iter().collect();
            if ident.is_empty() {
                return String::new();
            }
            let base = if let Some(k) = keyword_uid(&ident) {
                k.to_string()
            } else if scope.contains(&ident) {
                ident
            } else {
                links.get(&ident).cloned().unwrap_or(ident)
            };
            if c.get(*p) == Some(&'<') {
                *p += 1;
                let args = parse_list(c, p, '>', links, scope);
                let base = if base.contains('`') {
                    base
                } else {
                    format!("{base}`{}", args.len())
                };
                format!("{base}{{{}}}", args.join(","))
            } else {
                base
            }
        };
        while c.get(*p) == Some(&'[') {
            while let Some(&x) = c.get(*p) {
                *p += 1;
                out.push(x);
                if x == ']' {
                    break;
                }
            }
        }
        out
    }

    fn parse_list(
        c: &[char],
        p: &mut usize,
        close: char,
        links: &Links,
        scope: &[String],
    ) -> Vec<String> {
        let mut items = vec![];
        loop {
            skip_ws(c, p);
            match c.get(*p) {
                None => break,
                Some(&x) if x == close => {
                    *p += 1;
                    break;
                }
                Some(&',') => *p += 1,
                Some(_) => {
                    let before = *p;
                    items.push(parse_type(c, p, links, scope));
                    if *p == before {
                        *p += 1;
                    }
                }
            }
        }
        items
    }

    /// Attribute name as the JSON path spells it (`System.ObsoleteAttribute`), so the existing
    /// checks on attribute types apply to the declaration text too.
    fn attr_type(name: &str) -> String {
        match name {
            "NullableContext" | "Nullable" | "CompilerGenerated" | "IsReadOnly" => {
                format!("System.Runtime.CompilerServices.{name}Attribute")
            }
            "Obsolete" => "System.ObsoleteAttribute".into(),
            "Flags" => "System.FlagsAttribute".into(),
            "EditorBrowsable" => "System.ComponentModel.EditorBrowsableAttribute".into(),
            "DefaultMember" => "System.Reflection.DefaultMemberAttribute".into(),
            n if n.contains('.') || n.ends_with("Attribute") => n.to_string(),
            n => format!("{n}Attribute"),
        }
    }

    /// Argument as text: a named argument (`error: true`) gives its value, a string loses its
    /// quotes and an enum member its type name.
    fn attr_value(a: &str) -> String {
        let v = match a.split_once(':') {
            Some((k, v))
                if !k.trim().is_empty()
                    && k.trim().chars().all(|c| c.is_alphanumeric() || c == '_') =>
            {
                v.trim()
            }
            _ => a.trim(),
        };
        if let Some(q) = v.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
            return q.replace("\\\"", "\"");
        }
        match v.rsplit_once('.') {
            Some((_, last)) if !v.contains('"') => last.to_string(),
            _ => v.to_string(),
        }
    }

    fn attr_of(item: &str) -> RawAttr {
        let item = item.trim();
        let (name, args) = match item.find('(') {
            Some(i) => (
                item[..i].trim(),
                split_args(item[i + 1..].trim_end().trim_end_matches(')')),
            ),
            None => (item, vec![]),
        };
        RawAttr {
            ty: attr_type(name),
            arguments: args
                .iter()
                .map(|a| AttrArg {
                    value: Value::String(attr_value(a)),
                })
                .collect(),
        }
    }

    /// Attributes written in front of a declaration, as rendered by DocFX.
    pub(super) fn leading_attrs(s: &str) -> Vec<RawAttr> {
        let mut out = vec![];
        let mut s = s.trim_start();
        while s.starts_with('[') {
            let Some(end) = close_index(s, '[', ']') else {
                break;
            };
            for item in split_args(&s[1..end - 1]) {
                out.push(attr_of(&item));
            }
            s = s[end..].trim_start();
        }
        out
    }

    /// Parameter uids of a member uid (`Ns.T.M(System.Int32,System.String)`); `None` when the
    /// uid has no parameter list.
    fn uid_params(uid: &str) -> Option<Vec<String>> {
        let open = uid.find('(')?;
        let close = uid.rfind(')')?;
        (close > open).then(|| split_args(&uid[open + 1..close]))
    }

    /// Modifier, displayed type and name of one parameter of a declaration.
    fn item_parts(item: &str) -> (Option<String>, String, String) {
        let s = skip_attrs(item).trim();
        let mut s = top_level_eq(s).map_or(s, |e| s[..e].trim_end());
        let mut modifier = None;
        loop {
            let end = s.find(char::is_whitespace).unwrap_or(s.len());
            let tok = &s[..end];
            if !matches!(tok, "ref" | "out" | "in" | "params" | "this" | "scoped") {
                break;
            }
            modifier.get_or_insert_with(|| tok.to_string());
            s = s[end..].trim_start();
        }
        let (ty, name) = match s.rfind(char::is_whitespace) {
            Some(i) => (s[..i].trim(), s[i..].trim()),
            None => ("", s),
        };
        (
            modifier,
            ty.to_string(),
            name.trim_start_matches('@').to_string(),
        )
    }

    /// Displayed return type of a declaration (after its access and modifier keywords), or
    /// `None` for constructors and for members without one.
    fn return_text(rest: &str, kind: &str) -> Option<String> {
        let s = rest.trim();
        match kind {
            "constructor" => None,
            "operator" => {
                let i = s.find("operator ")?;
                let before = s[..i].trim();
                if before.is_empty() || before == "implicit" || before == "explicit" {
                    let after = &s[i + "operator ".len()..];
                    let end = after.find('(').unwrap_or(after.len());
                    Some(after[..end].trim().to_string()).filter(|t| !t.is_empty())
                } else {
                    Some(before.to_string())
                }
            }
            _ => {
                let s = s.strip_prefix("event ").unwrap_or(s);
                let end = s.find(['(', '{', ';', '=', '[']).unwrap_or(s.len());
                let head = s[..end].trim();
                let ty = if kind == "property" && s[end..].starts_with('[') {
                    head.strip_suffix("this").unwrap_or(head).trim()
                } else {
                    head.rfind(char::is_whitespace)
                        .map_or("", |i| head[..i].trim())
                };
                (!ty.is_empty()).then(|| ty.to_string())
            }
        }
    }

    /// Whether the member takes a parameter list, and its parameters with ids from the uid
    /// where the counts agree, else from the displayed types.
    fn params_of(
        uid: &str,
        kind: &str,
        rest: &str,
        p: &Page,
        scope: &[String],
    ) -> (bool, Vec<RawParam>) {
        let takes = matches!(kind, "constructor" | "method" | "operator")
            || (kind == "property" && rest.contains("this["));
        let items = match takes.then(|| param_list(rest).map(split_args)).flatten() {
            Some(items) => items,
            None => return (false, vec![]),
        };
        let from_uid = uid_params(uid).filter(|u| u.len() == items.len());
        let mut is_ext = false;
        let mut params = vec![];
        for (i, item) in items.iter().enumerate() {
            let (modifier, ty, name) = item_parts(item);
            if i == 0 && modifier.as_deref() == Some("this") {
                is_ext = true;
            }
            let uid_text = match &from_uid {
                Some(u) => u[i].clone(),
                None => to_uid(&ty, &p.links, scope),
            };
            params.push(RawParam {
                id: name,
                ty: Some(TypeObj {
                    uid: uid_text,
                    full_name: vec![lang(&ty)],
                }),
            });
        }
        (is_ext, params)
    }

    fn member_node(p: &Page, m: &Member, uid: &str, kind: &'static str) -> Node {
        let mut scope = p.tparams.clone();
        scope.extend(m.tparams.iter().cloned());
        let (_, _, rest) = leading(skip_attrs(&m.decl));
        let (is_ext, params) = params_of(uid, kind, rest, p, &scope);
        // A void member has no return section, as in the raw model.
        let ret = return_text(rest, kind)
            .filter(|t| t != "void")
            .map(|t| RawReturn {
                ty: Some(TypeObj {
                    uid: to_uid(&t, &p.links, &scope),
                    full_name: vec![lang(&t)],
                }),
            });
        Node {
            uid: uid.into(),
            kind: kind.into(),
            parent: json!(p.uid),
            syntax: Some(Syntax {
                content: vec![lang(&m.decl)],
                parameters: params,
                ret,
                type_params: m.tparams.iter().map(|t| TpId { id: t.clone() }).collect(),
            }),
            attributes: leading_attrs(&m.decl),
            summary: nonempty(&m.docs),
            is_extension_method: is_ext,
            ..Default::default()
        }
    }

    /// The `Invoke` of a delegate page, from its declaration (`public delegate void D(int x)`).
    fn invoke_node(p: &Page) -> Option<Node> {
        let (_, _, rest) = leading(skip_attrs(&p.decl));
        let rest = rest.strip_prefix("delegate ")?.trim_start();
        let paren = rest.find('(')?;
        let head = rest[..paren].trim();
        let ret = head
            .rfind(char::is_whitespace)
            .map_or("", |i| head[..i].trim());
        let content = format!("public {ret} Invoke{}", &rest[paren..]);
        let uid = format!("{}.Invoke", p.uid);
        let (_, _, sig) = leading(&content);
        let scope = p.tparams.clone();
        let (is_ext, params) = params_of(&uid, "method", sig, p, &scope);
        Some(Node {
            uid: uid.clone(),
            kind: "method".into(),
            parent: json!(p.uid),
            syntax: Some(Syntax {
                content: vec![lang(&content)],
                parameters: params,
                ret: (!ret.is_empty() && ret != "void").then(|| RawReturn {
                    ty: Some(TypeObj {
                        uid: to_uid(ret, &p.links, &scope),
                        full_name: vec![lang(ret)],
                    }),
                }),
                type_params: vec![],
            }),
            is_extension_method: is_ext,
            ..Default::default()
        })
    }

    fn names_in(e: ElementRef) -> Vec<String> {
        all(e, "span.parametername")
            .into_iter()
            .map(text_of)
            .collect()
    }

    /// Reads one type page. Returns `None` for pages that are not a type (namespace, toc,
    /// index).
    pub(super) fn page(source: &str) -> Option<Page> {
        let doc = Html::parse_document(source);
        let article = first(doc.root_element(), "article.content")?;
        let uid = article.value().attr("data-uid")?.to_string();
        let title = text_of(first(article, "h1")?);
        let kind = match title.split_once(' ').map_or(title.as_str(), |(k, _)| k) {
            "Class" => "class",
            "Struct" => "struct",
            "Interface" => "interface",
            "Enum" => "enum",
            "Delegate" => "delegate",
            _ => return None,
        };

        let mut links = Links::new();
        for a in all(article, "a.xref") {
            let text = text_of(a);
            if text.is_empty() || !text.chars().all(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            if let Some(u) = a.value().attr("href").and_then(|h| href_uid(h, &text)) {
                links.entry(text).or_insert(u);
            }
        }
        let own = uid
            .rsplit('.')
            .next()
            .unwrap_or(&uid)
            .split('`')
            .next()
            .unwrap_or("")
            .to_string();
        links.entry(own).or_insert(uid.clone());

        let mut namespace = String::new();
        let mut assembly = String::new();
        for h6 in all(article, "h6") {
            let t = text_of(h6);
            if let Some(v) = t.strip_prefix("Namespace:") {
                namespace = v.trim().to_string();
            } else if let Some(v) = t.strip_prefix("Assembly:") {
                assembly = v.trim().trim_end_matches(".dll").to_string();
            }
        }

        // Root first, up to the type itself, which DocFX writes as an unlinked `span`. Types
        // derived from it follow that entry, so the walk stops there.
        let mut inherits: Vec<String> = vec![];
        for d in all(article, "div.inheritance > div") {
            if first(d, "span.xref").is_some() {
                break;
            }
            inherits.push(to_uid(&text_of(d), &links, &[]));
        }
        let implements: Vec<String> = all(article, "div.implements > div")
            .into_iter()
            .map(|d| to_uid(&text_of(d), &links, &[]))
            .collect();

        let mut decl = String::new();
        let mut docs = String::new();
        let mut tparams = vec![];
        let mut members: Vec<Member> = vec![];
        let mut section: Option<&'static str> = None;
        let mut current: Option<usize> = None;
        let mut pending = Pending::Nothing;
        for el in all(article, "h3, h4, h5, pre, table, div.summary") {
            match el.value().name() {
                "h3" => {
                    section = section_kind(el.value().attr("id").unwrap_or(""));
                    current = None;
                    pending = Pending::Nothing;
                }
                "h4" => {
                    let Some(u) = el.value().attr("data-uid") else {
                        continue;
                    };
                    members.push(Member {
                        uid: Some(u.to_string()),
                        kind: section,
                        decl: String::new(),
                        docs: String::new(),
                        tparams: vec![],
                    });
                    current = Some(members.len() - 1);
                    pending = Pending::Nothing;
                }
                "h5" => {
                    let class = el.value().attr("class").unwrap_or("");
                    pending = if class.split_whitespace().any(|c| c == "declaration") {
                        Pending::Decl
                    } else if el
                        .value()
                        .attr("id")
                        .is_some_and(|i| i.ends_with("_syntax"))
                    {
                        Pending::Syntax
                    } else if class.split_whitespace().any(|c| c == "typeParameters") {
                        Pending::TypeParams
                    } else {
                        Pending::Other
                    };
                }
                "pre" => match std::mem::take(&mut pending) {
                    Pending::Decl => {
                        if let Some(i) = current {
                            members[i].decl = raw_text(el);
                        }
                    }
                    Pending::Syntax => decl = raw_text(el),
                    _ => {}
                },
                "table" => {
                    let p = std::mem::take(&mut pending);
                    if p == Pending::TypeParams {
                        let names = names_in(el);
                        match current {
                            Some(i) => members[i].tparams = names,
                            None => tparams = names,
                        }
                    } else if p == Pending::Nothing && current.is_none() && section == Some("field")
                    {
                        // Enum cases: the table lists names only, with no values.
                        for td in all(el, "td:first-child") {
                            members.push(Member {
                                uid: None,
                                kind: Some("field"),
                                decl: text_of(td),
                                docs: String::new(),
                                tparams: vec![],
                            });
                        }
                    }
                }
                _ => {
                    let t = text_of(el);
                    match current {
                        Some(i) => members[i].docs = t,
                        None => docs = t,
                    }
                }
            }
        }

        Some(Page {
            uid,
            kind,
            decl,
            docs,
            tparams,
            namespace,
            assembly,
            inherits,
            implements,
            members,
            links,
        })
    }

    /// Nodes for the JSON path's builder, one per type, with members nested as DocFX has them.
    pub(super) fn nodes(pages: &[Page]) -> (Vec<Node>, Vec<Unresolved>) {
        let uids: Vec<&str> = pages.iter().map(|p| p.uid.as_str()).collect();
        let mut out = vec![];
        let mut unresolved = vec![];
        for p in pages {
            // The enclosing type is the longest other type uid that prefixes this one.
            let parent = uids
                .iter()
                .copied()
                .filter(|u: &&str| {
                    p.uid.len() > u.len()
                        && p.uid.starts_with(*u)
                        && p.uid[u.len()..].starts_with('.')
                })
                .max_by_key(|u| u.len());
            let mut children = vec![];
            if p.kind == "delegate" {
                children.extend(invoke_node(p));
            } else {
                for m in &p.members {
                    let Some(kind) = m.kind else {
                        unresolved.push(Unresolved {
                            symbol: m.uid.clone(),
                            reason: "DocFX HTML section not read, member skipped".into(),
                        });
                        continue;
                    };
                    match &m.uid {
                        Some(u) => children.push(member_node(p, m, u, kind)),
                        None => children.push(Node {
                            uid: format!("{}.{}", p.uid, m.decl),
                            kind: "field".into(),
                            parent: json!(p.uid),
                            syntax: Some(Syntax {
                                content: vec![lang(&m.decl)],
                                ..Default::default()
                            }),
                            ..Default::default()
                        }),
                    }
                }
            }
            out.push(Node {
                uid: p.uid.clone(),
                kind: p.kind.into(),
                parent: parent.map_or(Value::Null, |x| json!(x)),
                namespace: nonempty(&p.namespace).map_or(Value::Null, |ns| json!({"uid": ns})),
                syntax: Some(Syntax {
                    content: vec![lang(&p.decl)],
                    parameters: vec![],
                    ret: None,
                    type_params: p.tparams.iter().map(|t| TpId { id: t.clone() }).collect(),
                }),
                children,
                attributes: leading_attrs(&p.decl),
                inheritance: p.inherits.iter().map(|x| json!(x)).collect(),
                implements: p.implements.iter().map(|x| json!(x)).collect(),
                assemblies: nonempty(&p.assembly).into_iter().collect(),
                summary: nonempty(&p.docs),
                values_unrendered: p.kind == "enum",
                ..Default::default()
            });
        }
        (out, unresolved)
    }
}

/// Last segment of a type uid, without its arity; nested types lose their owner's prefix.
fn strip_arity(uid: &str, parent: Option<&str>) -> String {
    let own = match parent {
        Some(p) => uid
            .strip_prefix(p)
            .and_then(|r| r.strip_prefix('.'))
            .unwrap_or(uid),
        None => uid.rsplit('.').next().unwrap_or(uid),
    };
    own.split('`').next().unwrap_or(own).to_string()
}

/// Effective visibility of a type: its own, capped by every enclosing type's.
fn effective_vis(by_uid: &BTreeMap<&str, &Node>, uid: Option<&str>, depth: usize) -> Visibility {
    let Some(n) = uid.and_then(|u| by_uid.get(u)) else {
        return Visibility::Public;
    };
    let parent = uid_of(&n.parent).filter(|p| by_uid.contains_key(p));
    let (vis, _, _) = leading(skip_attrs(content_csharp(&n.syntax)));
    let own = match vis {
        Some(v) => vis_of(&v),
        None if parent.is_none() => Visibility::Internal,
        None => Visibility::Private,
    };
    if depth >= 32 || parent.is_none() {
        return own;
    }
    let up = effective_vis(by_uid, parent, depth + 1);
    if rank(up) < rank(own) { up } else { own }
}

fn type_params(
    c: &Ctx,
    syntax: Option<&Syntax>,
    rest: &str,
    scope: &Scope,
    variance: &[Option<String>],
) -> Vec<TypeParam> {
    let Some(sy) = syntax else {
        return vec![];
    };
    let clauses = where_clauses(rest);
    sy.type_params
        .iter()
        .enumerate()
        .map(|(i, tp)| {
            let bounds = clauses
                .iter()
                .find(|(n, _)| *n == tp.id)
                .map(|(_, bs)| {
                    bs.iter()
                        .map(|b| {
                            let mut t = c.parse(b, &scope.names());
                            if matches!(
                                b.as_str(),
                                "class" | "struct" | "new()" | "notnull" | "unmanaged" | "default"
                            ) {
                                t.origin = Origin::Builtin;
                            }
                            t
                        })
                        .collect()
                })
                .unwrap_or_default();
            TypeParam {
                name: tp.id.clone(),
                bounds,
                variance: variance.get(i).cloned().flatten(),
                default: None,
            }
        })
        .collect()
}

/// Gives enum members without an explicit value the value C# would give them: the previous
/// value plus one, starting from zero.
fn number_enum_cases(members: &mut [Symbol]) {
    let mut next: Option<i64> = Some(0);
    for m in members.iter_mut().filter(|m| m.kind == Kind::EnumCase) {
        match m.value.as_deref().map(|v| v.parse::<i64>()) {
            Some(Ok(v)) => next = Some(v + 1),
            Some(Err(_)) => next = None,
            None => {
                m.value = next.map(|v| v.to_string());
                m.ext.insert("implicit_value".into(), json!(true));
                next = next.map(|v| v + 1);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct MemberSite<'a> {
    owner: &'a Node,
    scope: &'a Scope,
    context: Option<u8>,
    type_vis: Visibility,
    sealed_or_static: bool,
    type_kind: Kind,
}

/// Builds the symbol for one member, or `None` when the member kind is not known.
fn member_symbol(
    c: &Ctx,
    site: MemberSite,
    m: &Node,
    unresolved: &mut Vec<Unresolved>,
) -> Option<Symbol> {
    let owner = site.owner.uid.as_str();
    let name = member_name(&m.uid, owner);
    let (vis_kw, mods, rest) = leading(skip_attrs(content_csharp(&m.syntax)));
    let is_enum = site.type_kind == Kind::Enum;
    let is_interface = site.type_kind == Kind::Interface;
    let member_ctx = nullable_context(&m.attributes).or(site.context);

    let kind = match m.kind.as_str() {
        "constructor" => Kind::Constructor,
        "method" | "operator" => Kind::Method,
        "property" => Kind::Property,
        "field" if is_enum => Kind::EnumCase,
        "field" if mods.iter().any(|x| x == "const") => Kind::Constant,
        "field" => Kind::Field,
        "event" => Kind::Event,
        other => {
            unresolved.push(Unresolved {
                symbol: Some(m.uid.clone()),
                reason: format!("unknown DocFX member kind {other:?}, skipped"),
            });
            return None;
        }
    };

    let mut mscope = site.scope.clone();
    mscope.mps = m
        .syntax
        .as_ref()
        .map(|s| names_of(&s.type_params))
        .unwrap_or_default();
    let arity = mscope.mps.len();

    let vis_defaulted = vis_kw.is_none();
    let raw_vis = vis_kw.unwrap_or_else(|| {
        if is_enum || is_interface {
            "public".into()
        } else {
            "private".into()
        }
    });
    let mv = vis_of(&raw_vis);
    let mut vis = if rank(site.type_vis) < rank(mv) {
        site.type_vis
    } else {
        mv
    };
    if vis == Visibility::Protected && site.sealed_or_static {
        vis = Visibility::Internal;
    }

    let callable_kind = matches!(kind, Kind::Constructor | Kind::Method);
    let indexer = m.kind == "property" && rest.contains("this[");
    let sig =
        (callable_kind || indexer || m.syntax.as_ref().is_some_and(|s| !s.parameters.is_empty()))
            .then(|| callable(c, m, &mscope, member_ctx));

    let ret_uid = m
        .syntax
        .as_ref()
        .and_then(|s| s.ret.as_ref())
        .and_then(|r| r.ty.as_ref());
    let ret_clr = ret_uid.map(|t| clr_text(&t.uid, &mscope.tps, &mscope.mps));
    let ret_suffix = match (name.as_str(), &ret_clr) {
        ("op_Implicit" | "op_Explicit", Some(r)) => format!("->{r}"),
        _ => String::new(),
    };
    let arity_suffix = if arity > 0 {
        format!("``{arity}")
    } else {
        String::new()
    };
    let params_part = match &sig {
        Some(cs) => format!("({})", cs.ids.join(",")),
        None => String::new(),
    };
    let mid = format!("{owner}#{name}{arity_suffix}{params_part}{ret_suffix}");

    let mut s = Symbol::new(mid.clone(), kind, name.clone());
    s.parent = Some(owner.to_string());
    s.visibility = vis;
    s.modifiers = mods
        .iter()
        .filter(|x| x.as_str() != "async")
        .cloned()
        .collect();
    if mods.iter().any(|x| x == "async") {
        s.ext.insert("async".into(), json!(true));
    }
    if m.is_extension_method {
        s.ext.insert("extension".into(), json!(true));
    }
    if m.kind == "operator" {
        s.ext.insert("operator".into(), json!(true));
    }
    if m.kind == "property" {
        let (getter, setter, init) = accessors(rest, &raw_vis);
        s.ext.insert("getter".into(), json!(getter));
        s.ext.insert("setter".into(), json!(setter));
        if init {
            s.ext.insert("init_only".into(), json!(true));
        }
    }
    if raw_vis != "public" {
        s.ext.insert("accessibility".into(), json!(raw_vis));
    }
    if vis_defaulted {
        s.ext.insert("default_visibility".into(), json!(true));
    }
    s.ext.insert("kind".into(), json!(m.kind));
    s.ext.insert("id".into(), json!(m.uid));
    s.ext.insert("visibility".into(), json!(raw_vis));
    if m.attributes
        .iter()
        .any(|a| a.ty.ends_with("CompilerGeneratedAttribute"))
    {
        s.ext.insert("compiler_generated".into(), json!(true));
    }
    s.docs = m.summary.clone().filter(|d| !d.is_empty());
    s.annotations = m
        .attributes
        .iter()
        .filter(|a| !is_compiler_noise(a))
        .map(annotation)
        .collect();
    s.deprecated = deprecation(&m.attributes);
    s.internal = hidden_from_editor(&m.attributes);
    s.type_params = type_params(c, m.syntax.as_ref(), rest, &mscope, &[]);

    let returns = ret_uid.map(|r| type_ref(c, r, &mscope, member_ctx));
    if let Some(r) = &returns {
        s.ext.insert("returnNullable".into(), json!(r.nullable));
    }
    if let Some(cs) = &sig {
        if !cs.param_ext.is_empty() {
            s.ext.insert("parameters".into(), json!(cs.param_ext));
        }
        if !cs.in_params.is_empty() {
            s.ext.insert("in_params".into(), json!(cs.in_params));
        }
        if !cs.matched {
            unresolved.push(Unresolved {
                symbol: Some(mid.clone()),
                reason: "C# parameter list does not match the DocFX parameters; modifiers and defaults not applied".into(),
            });
        }
    }

    match kind {
        Kind::Constructor | Kind::Method => {
            if let Some(cs) = sig {
                let void = ret_uid.is_none_or(|r| r.uid == "System.Void");
                s.signature = Some(Signature {
                    params: cs.params,
                    returns: if void { None } else { returns },
                    throws: vec![],
                });
            }
        }
        Kind::Property if indexer => {
            if let Some(cs) = sig {
                s.signature = Some(Signature {
                    params: cs.params,
                    returns: returns.clone(),
                    throws: vec![],
                });
            }
            s.ty = returns;
        }
        Kind::Property | Kind::Field | Kind::Constant | Kind::Event => {
            s.ty = returns;
        }
        Kind::EnumCase => {}
        _ => {}
    }
    if matches!(kind, Kind::Constant | Kind::EnumCase) {
        s.value = top_level_eq(rest).map(|e| rest[e + 1..].trim().to_string());
    }
    Some(s)
}

/// Accessor visibility of a property (`get`, `set` or `init`). Missing accessors give `None`;
/// an accessor with no keyword takes the property's visibility.
fn accessors(rest: &str, prop_vis: &str) -> (Option<String>, Option<String>, bool) {
    let Some(open) = rest.find('{') else {
        return (None, None, false);
    };
    let close = rest.rfind('}').unwrap_or(rest.len());
    let mut getter = None;
    let mut setter = None;
    let mut init = false;
    for stmt in rest[open + 1..close].split(';') {
        let toks: Vec<&str> = stmt.split_whitespace().collect();
        let Some(last) = toks.last() else {
            continue;
        };
        let vis = toks
            .iter()
            .find(|t| VIS.contains(t))
            .map_or_else(|| prop_vis.to_string(), |t| t.to_string());
        match *last {
            "get" => getter = Some(vis),
            "set" => setter = Some(vis),
            "init" => {
                setter = Some(vis);
                init = true;
            }
            _ => {}
        }
    }
    (getter, setter, init)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLIENT: &str =
        include_str!("../../../languages/dotnet/fixtures/samples/docfx-rawmodel-sample.json");

    fn one(json: &str) -> Snapshot {
        adapt_many(&[json]).unwrap()
    }

    fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
    }

    #[test]
    fn sample_client_members_and_header() {
        let s = one(CLIENT);
        assert_eq!(s.language, "dotnet");
        assert_eq!(s.package, "Demo.Lib");
        assert_eq!(s.source.format_version.as_deref(), Some("docfx-raw-model"));
        let c = get(&s, "Demo.Lib.Client");
        assert_eq!(c.kind, Kind::Class);
        assert_eq!(c.visibility, Visibility::Public);
        let ctor = get(&s, "Demo.Lib.Client#.ctor(Demo.Lib.ITransport)");
        assert_eq!(ctor.kind, Kind::Constructor);
        assert_eq!(ctor.visibility, Visibility::Public);
        let p = ctor.signature.as_ref().unwrap().params[0].clone();
        assert_eq!(p.name, "transport");
        assert_eq!(p.kind, ParamKind::Positional);
        // ITransport is not in this single-file input, so it is own-package but has no target.
        assert_eq!(p.ty.as_ref().unwrap().origin, Origin::Internal);
        assert_eq!(p.ty.as_ref().unwrap().target, None);
    }

    #[test]
    fn leak_return_type_is_kept_with_origin() {
        let s = one(CLIENT);
        let peek = get(&s, "Demo.Lib.Client#Peek()");
        let ret = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.text, "Demo.Lib.Internal.Plumbing");
        assert_eq!(ret.origin, Origin::Internal);
        assert!(s.symbols.iter().all(|x| x.id != "Dep.Headers"));
    }

    #[test]
    fn external_return_type_is_external() {
        let s = one(CLIENT);
        let ret = get(&s, "Demo.Lib.Client#GetHeaders()")
            .signature
            .clone()
            .unwrap()
            .returns
            .unwrap();
        assert_eq!(ret.text, "Dep.Headers");
        assert_eq!(ret.origin, Origin::External);
    }

    #[test]
    fn modifiers_and_visibility_come_from_csharp_text() {
        let raw = r#"{"type":"class","uid":"A.Box`1","assemblies":["A"],"namespace":{"uid":"A"},
          "syntax":{"content":[{"lang":"csharp","value":"[NullableContext(1)]\npublic abstract class Box<T> where T : class, new()"}],
            "typeParameters":[{"id":"T"}]},
          "children":[
            {"uid":"A.Box`1.Get(`0)","type":"method",
             "syntax":{"content":[{"lang":"csharp","value":"protected abstract T? Get(T key)"}],
               "parameters":[{"id":"key","type":{"uid":"{T}","fullName":[{"lang":"csharp","value":"T"}]}}],
               "return":{"type":{"uid":"{T}","fullName":[{"lang":"csharp","value":"T?"}]}}}},
            {"uid":"A.Box`1.Limit","type":"field",
             "syntax":{"content":[{"lang":"csharp","value":"public const int Limit = 10"}],
               "return":{"type":{"uid":"System.Int32","fullName":[{"lang":"csharp","value":"int"}]}}}},
            {"uid":"A.Box`1.Count","type":"property",
             "syntax":{"content":[{"lang":"csharp","value":"public static int Count { get; private set; }"}],
               "return":{"type":{"uid":"System.Int32","fullName":[{"lang":"csharp","value":"int"}]}}}}
          ]}"#;
        let s = one(raw);
        let b = get(&s, "A.Box`1");
        assert_eq!(b.name, "Box");
        assert_eq!(b.visibility, Visibility::Public);
        assert_eq!(b.modifiers, vec!["abstract"]);
        assert_eq!(b.type_params[0].name, "T");
        assert_eq!(b.type_params[0].bounds[0].text, "class");
        assert_eq!(b.type_params[0].bounds[0].origin, Origin::Builtin);
        assert_eq!(b.type_params[0].bounds[1].text, "new()");
        let g = get(&s, "A.Box`1#Get(T)");
        assert_eq!(g.visibility, Visibility::Protected);
        assert_eq!(g.modifiers, vec!["abstract"]);
        let r = g.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(r.text, "T?");
        assert_eq!(r.origin, Origin::TypeParam);
        assert_eq!(r.nullable, Some(true));
        let limit = get(&s, "A.Box`1#Limit");
        assert_eq!(limit.kind, Kind::Constant);
        assert_eq!(limit.modifiers, vec!["const"]);
        assert_eq!(limit.value.as_deref(), Some("10"));
        assert_eq!(limit.visibility, Visibility::Public);
        let count = get(&s, "A.Box`1#Count");
        assert_eq!(count.modifiers, vec!["static"]);
        assert_eq!(count.ext["setter"], json!("private"));
        assert_eq!(count.ext["getter"], json!("public"));
    }

    #[test]
    fn by_ref_keywords_and_defaults_come_from_text() {
        let raw = r#"{"type":"class","uid":"A.K","assemblies":["A"],"namespace":{"uid":"A"},
          "syntax":{"content":[{"lang":"csharp","value":"public class K"}]},
          "children":[
            {"uid":"A.K.Run(System.Int32@,System.Int32@,System.String)","type":"method",
             "syntax":{"content":[{"lang":"csharp","value":"public void Run(ref int a, out int b, string s = \"x,y\")"}],
               "parameters":[
                 {"id":"a","type":{"uid":"System.Int32@","fullName":[{"lang":"csharp","value":"int"}]}},
                 {"id":"b","type":{"uid":"System.Int32@","fullName":[{"lang":"csharp","value":"int"}]}},
                 {"id":"s","type":{"uid":"System.String","fullName":[{"lang":"csharp","value":"string"}]}}]}}]}"#;
        let s = one(raw);
        let m = get(
            &s,
            "A.K#Run(ref System.Int32,out System.Int32,System.String)",
        );
        let ps = &m.signature.as_ref().unwrap().params;
        assert_eq!(ps[0].kind, ParamKind::ByRef);
        assert_eq!(ps[1].kind, ParamKind::Out);
        assert_eq!(ps[2].kind, ParamKind::Positional);
        assert!(ps[2].optional);
        assert_eq!(ps[2].default.as_deref(), Some("\"x,y\""));
        assert_eq!(m.visibility, Visibility::Public);
    }

    #[test]
    fn defaults_follow_csharp_rules() {
        let raw = r#"{"type":"interface","uid":"A.I","assemblies":["A"],"namespace":{"uid":"A"},
          "syntax":{"content":[{"lang":"csharp","value":"public interface I"}]},
          "children":[
            {"uid":"A.I.Value","type":"property","syntax":{"content":[{"lang":"csharp","value":"int Value { get; }"}],
               "return":{"type":{"uid":"System.Int32","fullName":[{"lang":"csharp","value":"int"}]}}}},
            {"uid":"A.I.Run","type":"method","syntax":{"content":[{"lang":"csharp","value":"void Run()"}]}}]}"#;
        let s = one(raw);
        let v = get(&s, "A.I#Value");
        assert_eq!(v.visibility, Visibility::Public);
        assert_eq!(v.ext["default_visibility"], json!(true));
        assert_eq!(v.ext["getter"], json!("public"));
        assert_eq!(v.ext["setter"], json!(null));
        let r = get(&s, "A.I#Run()");
        assert_eq!(r.visibility, Visibility::Public);
        assert!(r.signature.as_ref().unwrap().returns.is_none());
    }

    #[test]
    fn enum_values_and_flags() {
        let raw = r#"{"type":"enum","uid":"A.Flags","assemblies":["A"],"namespace":{"uid":"A"},
          "attributes":[{"type":"System.FlagsAttribute","arguments":[]}],
          "syntax":{"content":[{"lang":"csharp","value":"[Flags]\npublic enum Flags : byte"}]},
          "children":[
            {"uid":"A.Flags.None","type":"field","syntax":{"content":[{"lang":"csharp","value":"None = 0"}]}},
            {"uid":"A.Flags.A","type":"field","syntax":{"content":[{"lang":"csharp","value":"A = 4"}]}},
            {"uid":"A.Flags.B","type":"field","syntax":{"content":[{"lang":"csharp","value":"B"}]}}]}"#;
        let s = one(raw);
        let e = get(&s, "A.Flags");
        assert_eq!(e.ext["underlying_type"], json!("System.Byte"));
        assert_eq!(e.ext["flags"], json!(true));
        assert_eq!(get(&s, "A.Flags#A").value.as_deref(), Some("4"));
        let b = get(&s, "A.Flags#B");
        assert_eq!(b.kind, Kind::EnumCase);
        assert_eq!(b.value.as_deref(), Some("5"));
        assert_eq!(b.ext["implicit_value"], json!(true));
    }

    #[test]
    fn obsolete_and_editor_browsable_map_to_flags() {
        let raw = r#"{"type":"class","uid":"A.C","assemblies":["A"],"namespace":{"uid":"A"},
          "syntax":{"content":[{"lang":"csharp","value":"public class C"}]},
          "children":[
            {"uid":"A.C.Old","type":"method","syntax":{"content":[{"lang":"csharp","value":"[Obsolete(\"use New\", true)]\npublic void Old()"}]},
             "attributes":[{"type":"System.ObsoleteAttribute","arguments":[{"type":"System.String","value":"use New"},{"type":"System.Boolean","value":true}]}]},
            {"uid":"A.C.Hidden","type":"method","syntax":{"content":[{"lang":"csharp","value":"[EditorBrowsable(EditorBrowsableState.Never)]\npublic void Hidden()"}]},
             "attributes":[{"type":"System.ComponentModel.EditorBrowsableAttribute","arguments":[{"type":"System.ComponentModel.EditorBrowsableState","value":1}]}]}]}"#;
        let s = one(raw);
        let o = get(&s, "A.C#Old()");
        let d = o.deprecated.as_ref().unwrap();
        assert_eq!(d.message.as_deref(), Some("use New"));
        assert!(d.for_removal);
        assert!(o.annotations[0].starts_with("System.ObsoleteAttribute("));
        assert!(get(&s, "A.C#Hidden()").internal);
    }

    #[test]
    fn nested_types_and_compiler_members() {
        let outer = r#"{"type":"class","uid":"A.Outer","assemblies":["A"],"namespace":{"uid":"A"},
          "syntax":{"content":[{"lang":"csharp","value":"public class Outer"}]},"children":[]}"#;
        let inner = r#"{"type":"class","uid":"A.Outer.Inner","assemblies":["A"],"parent":{"uid":"A.Outer"},"namespace":{"uid":"A"},
          "syntax":{"content":[{"lang":"csharp","value":"internal class Inner"}]},
          "children":[{"uid":"A.Outer.Inner.<Clone>$","type":"method","syntax":{"content":[{"lang":"csharp","value":"public void <Clone>$()"}]}}]}"#;
        let s = adapt_many(&[outer, inner]).unwrap_or_else(|e| panic!("{e:#}"));
        let inner = get(&s, "A.Outer.Inner");
        assert_eq!(inner.parent.as_deref(), Some("A.Outer"));
        assert_eq!(inner.name, "Inner");
        assert_eq!(inner.visibility, Visibility::Internal);
        assert!(s.symbols.iter().all(|x| !x.id.contains('<')));
    }

    #[test]
    fn delegate_invoke_goes_on_the_type() {
        let raw = r#"{"type":"delegate","uid":"A.Handler","assemblies":["A"],"namespace":{"uid":"A"},
          "syntax":{"content":[{"lang":"csharp","value":"public delegate void Handler(object sender, int n)"}]},
          "children":[
            {"uid":"A.Handler.Invoke(System.Object,System.Int32)","type":"method",
             "syntax":{"content":[{"lang":"csharp","value":"public virtual void Invoke(object sender, int n)"}],
               "parameters":[{"id":"sender","type":{"uid":"System.Object"}},{"id":"n","type":{"uid":"System.Int32"}}]}},
            {"uid":"A.Handler.BeginInvoke(System.Object)","type":"method","syntax":{"content":[{"lang":"csharp","value":"public virtual IAsyncResult BeginInvoke(object sender)"}]}}]}"#;
        let s = one(raw);
        assert_eq!(s.symbols.len(), 1);
        let d = get(&s, "A.Handler");
        assert_eq!(d.kind, Kind::Other);
        assert_eq!(d.signature.as_ref().unwrap().params.len(), 2);
    }

    #[test]
    fn generic_method_and_positional_references() {
        let raw = r#"{"type":"class","uid":"A.Repo`1","assemblies":["A"],"namespace":{"uid":"A"},
          "syntax":{"content":[{"lang":"csharp","value":"public class Repo<T>"}],"typeParameters":[{"id":"T"}]},
          "children":[
            {"uid":"A.Repo`1.Make``1(``0,System.Collections.Generic.List{`0})","type":"method",
             "syntax":{"content":[{"lang":"csharp","value":"public TOut Make<TOut>(TOut x, List<T> y) where TOut : notnull"}],
               "typeParameters":[{"id":"TOut"}],
               "parameters":[
                 {"id":"x","type":{"uid":"``0","fullName":[{"lang":"csharp","value":"TOut"}]}},
                 {"id":"y","type":{"uid":"System.Collections.Generic.List{`0}","fullName":[{"lang":"csharp","value":"List<T>"}]}}],
               "return":{"type":{"uid":"``0","fullName":[{"lang":"csharp","value":"TOut"}]}}}}]}"#;
        let s = one(raw);
        let m = get(
            &s,
            "A.Repo`1#Make``1(TOut,System.Collections.Generic.List<T>)",
        );
        assert_eq!(m.name, "Make");
        assert_eq!(m.type_params[0].name, "TOut");
        assert_eq!(m.type_params[0].bounds[0].text, "notnull");
        let sig = m.signature.as_ref().unwrap();
        assert_eq!(
            sig.params[1].ty.as_ref().unwrap().args[0].origin,
            Origin::TypeParam
        );
        assert_eq!(sig.returns.as_ref().unwrap().origin, Origin::TypeParam);
    }

    #[test]
    fn nullability_uses_question_mark_and_context() {
        let raw = r#"{"type":"class","uid":"A.N","assemblies":["A"],"namespace":{"uid":"A"},
          "attributes":[{"type":"System.Runtime.CompilerServices.NullableContextAttribute","arguments":[{"type":"System.Byte","value":1}]}],
          "syntax":{"content":[{"lang":"csharp","value":"public class N"}]},
          "children":[
            {"uid":"A.N.Pick(System.String,System.String)","type":"method",
             "syntax":{"content":[{"lang":"csharp","value":"public string? Pick(string a, int? b)"}],
               "parameters":[
                 {"id":"a","type":{"uid":"System.String","fullName":[{"lang":"csharp","value":"string"}]}},
                 {"id":"b","type":{"uid":"System.Nullable{System.Int32}","fullName":[{"lang":"csharp","value":"int?"}]}}],
               "return":{"type":{"uid":"System.String","fullName":[{"lang":"csharp","value":"string?"}]}}}}]}"#;
        let s = one(raw);
        let m = get(&s, "A.N#Pick(System.String,System.Nullable<System.Int32>)");
        let sig = m.signature.as_ref().unwrap();
        assert_eq!(sig.params[0].ty.as_ref().unwrap().nullable, Some(false));
        assert_eq!(sig.params[1].ty.as_ref().unwrap().nullable, Some(true));
        assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "System.Int32?");
        assert_eq!(sig.returns.as_ref().unwrap().nullable, Some(true));
    }

    /// `docfx metadata` + `build` with `exportRawModel` on languages/dotnet/fixtures/leakdemo (all members
    /// and types, no default filter).
    const LEAK: [&str; 8] = [
        include_str!(
            "../../../languages/dotnet/fixtures/samples/leakdemo-docfx/Demo.Lib.Client.raw.json"
        ),
        include_str!(
            "../../../languages/dotnet/fixtures/samples/leakdemo-docfx/Demo.Lib.Internal.Cache.raw.json"
        ),
        include_str!(
            "../../../languages/dotnet/fixtures/samples/leakdemo-docfx/Demo.Lib.Internal.Plumbing.raw.json"
        ),
        include_str!(
            "../../../languages/dotnet/fixtures/samples/leakdemo-docfx/Demo.Lib.Internal.raw.json"
        ),
        include_str!(
            "../../../languages/dotnet/fixtures/samples/leakdemo-docfx/Demo.Lib.ITransport.raw.json"
        ),
        include_str!(
            "../../../languages/dotnet/fixtures/samples/leakdemo-docfx/Demo.Lib.Response.raw.json"
        ),
        include_str!("../../../languages/dotnet/fixtures/samples/leakdemo-docfx/Demo.Lib.raw.json"),
        include_str!("../../../languages/dotnet/fixtures/samples/leakdemo-docfx/toc.raw.json"),
    ];

    fn leak() -> Snapshot {
        adapt_many(&LEAK).unwrap()
    }

    #[test]
    fn leak_demo_hidden_type_is_flagged_internal() {
        let s = leak();
        let p = get(&s, "Demo.Lib.Internal.Plumbing");
        assert!(p.internal, "EditorBrowsable(Never) must set internal");
        assert_eq!(p.deprecated, None);
        let c = get(&s, "Demo.Lib.Internal.Cache");
        assert_eq!(c.visibility, Visibility::Internal);
        assert!(c.modifiers.contains(&"sealed".to_string()));
    }

    #[test]
    fn leak_demo_peek_returns_hidden_type() {
        let s = leak();
        let peek = get(&s, "Demo.Lib.Client#Peek()");
        assert_eq!(peek.visibility, Visibility::Public);
        let ret = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.text, "Demo.Lib.Internal.Plumbing");
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target.as_deref(), Some("Demo.Lib.Internal.Plumbing"));
    }

    #[test]
    fn leak_demo_internal_member_is_kept_with_visibility() {
        let s = leak();
        let warm = get(&s, "Demo.Lib.Client#Warm()");
        assert_eq!(warm.visibility, Visibility::Internal);
        assert_eq!(warm.ext["accessibility"], json!("internal"));
    }

    #[test]
    fn leak_demo_dependency_type_is_external() {
        let s = leak();
        let ret = get(&s, "Demo.Lib.Client#GetHeaders()")
            .signature
            .clone()
            .unwrap()
            .returns
            .unwrap();
        assert_eq!(ret.text, "Dep.Headers");
        assert_eq!(ret.origin, Origin::External);
        assert!(s.symbols.iter().all(|x| x.id != "Dep.Headers"));
    }

    #[test]
    fn leak_demo_transport_interface_is_exposed_and_namespaces_skipped() {
        let s = leak();
        assert_eq!(get(&s, "Demo.Lib.ITransport").kind, Kind::Interface);
        let ctor = get(&s, "Demo.Lib.Client#.ctor(Demo.Lib.ITransport)");
        assert_eq!(
            ctor.signature.as_ref().unwrap().params[0]
                .ty
                .as_ref()
                .unwrap()
                .target
                .as_deref(),
            Some("Demo.Lib.ITransport")
        );
        assert!(
            s.symbols
                .iter()
                .all(|x| x.id != "Demo.Lib" && x.id != "Demo.Lib.Internal")
        );
        assert!(s.symbols.iter().all(|x| x.kind != Kind::Package));
    }

    #[test]
    fn errors_and_empty_inputs() {
        assert!(adapt_many(&[]).is_err());
        assert!(adapt_many(&["not json"]).is_err());
        assert!(adapt_many(&[r#"{"type":"namespace","uid":"A"}"#]).is_err());
    }

    /// A real `docfx build` page for `Rich.Repo<T>` (generic, abstract, nullable members).
    const REPO_PAGE: &str =
        include_str!("../../../languages/dotnet/fixtures/samples/docfx-html/Rich.Repo-1.html");

    /// A minimal DocFX type page: its title, namespace and syntax, then `body`.
    fn type_page(kind_word: &str, name: &str, uid: &str, decl: &str, body: &str) -> String {
        format!(
            r#"<html><body><article class="content wrap" id="_content" data-uid="{uid}">
<h1 id="t" data-uid="{uid}" class="text-break">{kind_word} {name}</h1>
<h6><strong>Namespace</strong>: <a class="xref" href="Lib.html">Lib</a></h6>
<h6><strong>Assembly</strong>: Lib.dll</h6>
<h5 id="t_syntax">Syntax</h5>
<div class="codewrapper"><pre><code class="lang-csharp hljs">{decl}</code></pre></div>
{body}
</article></body></html>"#
        )
    }

    /// One member heading with its declaration, as DocFX writes it.
    fn member_block(uid: &str, decl: &str) -> String {
        format!(
            r#"<h4 id="m" data-uid="{uid}">Name</h4>
<h5 class="declaration">Declaration</h5>
<div class="codewrapper"><pre><code class="lang-csharp hljs">{decl}</code></pre></div>"#
        )
    }

    fn html_snapshot(pages: &[&str]) -> Snapshot {
        adapt_html(pages).unwrap()
    }

    #[test]
    fn html_generic_type_members_come_from_the_page() {
        let s = html_snapshot(&[REPO_PAGE]);
        assert_eq!(s.source.format_version.as_deref(), Some("docfx-html"));
        let repo = get(&s, "Rich.Repo`1");
        assert_eq!(repo.kind, Kind::Class);
        assert_eq!(repo.modifiers, vec!["abstract"]);
        assert_eq!(repo.type_params[0].name, "T");
        assert_eq!(repo.ext.get("source"), Some(&serde_json::json!("html")));
        assert_eq!(repo.supertypes[0].relation, "implements");
        assert_eq!(repo.supertypes[0].ty.origin, Origin::Internal);

        // Parameter ids come from the member's data-uid; `System.Int32[]` is the variadic.
        let create = get(&s, "Rich.Repo`1#Create(System.String,System.Int32[])");
        assert!(create.modifiers.contains(&"static".to_string()));
        let sig = create.signature.as_ref().unwrap();
        assert_eq!(sig.params[1].kind, ParamKind::Variadic);
        assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "System.Int32[]");
        // `Repo<T>?` is annotated from its `?` in the rendered return type.
        assert_eq!(sig.returns.as_ref().unwrap().nullable, Some(true));

        // A `string?` property is annotated; the indexer returns the type parameter.
        assert_eq!(
            get(&s, "Rich.Repo`1#Label").ty.as_ref().unwrap().nullable,
            Some(true)
        );
        let item = get(&s, "Rich.Repo`1#Item(System.Int32)");
        assert_eq!(item.kind, Kind::Property);
        assert_eq!(
            item.signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .origin,
            Origin::TypeParam
        );

        let limit = get(&s, "Rich.Repo`1#Limit");
        assert_eq!(limit.kind, Kind::Constant);
        assert_eq!(limit.value.as_deref(), Some("10"));
        assert_eq!(
            get(&s, "Rich.Repo`1#.ctor()").visibility,
            Visibility::Protected
        );
    }

    #[test]
    fn html_nullable_context_and_extension_and_obsolete_come_from_the_declarations() {
        let body = format!(
            "<h3 id=\"methods\">Methods</h3>{}{}",
            member_block(
                "Lib.Ext.Shout(System.String)",
                "[NullableContext(1)]\npublic static string Shout(this string s)"
            ),
            member_block(
                "Lib.Ext.Old",
                "[Obsolete(&quot;use Save2&quot;, error: true)]\npublic void Old()"
            ),
        );
        let page = type_page("Class", "Ext", "Lib.Ext", "public static class Ext", &body);
        let s = html_snapshot(&[&page]);

        let shout = get(&s, "Lib.Ext#Shout(System.String)");
        assert_eq!(shout.ext.get("extension"), Some(&serde_json::json!(true)));
        // Not-annotated under NullableContext(1): the return is not nullable.
        assert_eq!(
            shout
                .signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .nullable,
            Some(false)
        );

        let old = get(&s, "Lib.Ext#Old()");
        let dep = old.deprecated.as_ref().unwrap();
        assert_eq!(dep.message.as_deref(), Some("use Save2"));
        assert!(dep.for_removal);
        // A void member has no return, as in the JSON path.
        assert!(old.signature.as_ref().unwrap().returns.is_none());
    }

    #[test]
    fn html_enum_cases_have_no_values_and_say_so() {
        let body = r#"<h3 id="fields">Fields</h3>
<table><thead><tr><th>Name</th><th>Description</th></tr></thead><tbody>
<tr><td id="Lib_Color_Red">Red</td><td></td></tr>
<tr><td id="Lib_Color_Green">Green</td><td></td></tr>
</tbody></table>"#;
        let page = type_page("Enum", "Color", "Lib.Color", "public enum Color", body);
        let s = html_snapshot(&[&page]);
        let red = get(&s, "Lib.Color#Red");
        assert_eq!(red.kind, Kind::EnumCase);
        assert_eq!(red.value, None);
        assert_eq!(
            red.ext.get("value_unrendered"),
            Some(&serde_json::json!(true))
        );
        assert!(
            s.unresolved
                .iter()
                .any(|u| u.reason.contains("enum member values are not rendered"))
        );
    }

    #[test]
    fn html_delegate_invoke_signature_is_read_from_the_declaration() {
        let body = r#"<h5 class="parameters">Parameters</h5>
<table><tbody><tr><td><a class="xref" href="https://learn.microsoft.com/dotnet/api/system.eventargs">EventArgs</a></td><td><span class="parametername">e</span></td><td></td></tr></tbody></table>"#;
        let page = type_page(
            "Delegate",
            "Handler",
            "Lib.Handler",
            "public delegate void Handler(object sender, EventArgs e)",
            body,
        );
        let s = html_snapshot(&[&page]);
        let h = get(&s, "Lib.Handler");
        assert_eq!(h.ext.get("delegate"), Some(&serde_json::json!(true)));
        let sig = h.signature.as_ref().unwrap();
        assert_eq!(sig.params.len(), 2);
        assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
        assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "System.EventArgs");
        assert_eq!(sig.params[1].ty.as_ref().unwrap().origin, Origin::Builtin);
        assert!(sig.returns.is_none());
    }

    #[test]
    fn html_nested_type_takes_its_parent_from_the_uid() {
        let outer = type_page("Class", "Outer", "Lib.Outer", "public class Outer", "");
        let inner = type_page(
            "Class",
            "Outer.Inner",
            "Lib.Outer.Inner",
            "public class Outer.Inner",
            "",
        );
        let s = html_snapshot(&[&outer, &inner]);
        assert_eq!(
            get(&s, "Lib.Outer.Inner").parent.as_deref(),
            Some("Lib.Outer")
        );
        assert_eq!(get(&s, "Lib.Outer").parent, None);
    }

    #[test]
    fn html_skips_namespace_pages_and_fails_without_a_type() {
        let namespace = r#"<html><body><article class="content wrap" data-uid="Lib">
<h1 id="n" data-uid="Lib" class="text-break">Namespace Lib</h1></article></body></html>"#;
        let e = adapt_html(&[namespace]).unwrap_err();
        assert!(e.to_string().contains("no DocFX type page"), "{e}");
        assert!(adapt_html(&[]).is_err());

        let class = type_page("Class", "Widget", "Lib.Widget", "public class Widget", "");
        let s = html_snapshot(&[namespace, &class]);
        assert_eq!(s.symbols.len(), 1);
        assert_eq!(s.symbols[0].id, "Lib.Widget");
    }

    #[test]
    fn html_member_in_a_section_not_read_is_reported_not_dropped() {
        let body = format!(
            "<h3 id=\"explicit-interface-implementations\">Explicit</h3>{}",
            member_block("Lib.Widget.Lib#IThing#Run", "void IThing.Run()"),
        );
        let page = type_page(
            "Class",
            "Widget",
            "Lib.Widget",
            "public class Widget",
            &body,
        );
        let s = html_snapshot(&[&page]);
        assert!(s.symbols.iter().all(|x| !x.id.contains("Run")));
        assert!(s.unresolved.iter().any(|u| {
            u.symbol.as_deref() == Some("Lib.Widget.Lib#IThing#Run")
                && u.reason.contains("section not read")
        }));
    }
}
