//! TypeDoc JSON (`typedoc --json`, `schemaVersion` 2.x) to the shared [`Snapshot`]. The HTML
//! pages of `typedoc --html` are read too (see [`adapt_html`]).
//!
//! Decisions:
//! - Ids are built from names only. Members of classes and interfaces use `Owner#member`
//!   (instances) or `Owner.member` (static members, namespace members, enum members).
//!   Callables append their parameter types, `f(string)`, `Impl#constructor(string,number,...string)`,
//!   so every overload is its own `Function`/`Method` symbol. Accessors are one `Property`
//!   symbol (`ext.accessor` = `get`, `set` or `get/set`; getter-only adds `readonly`).
//!   Interface call signatures are `Method` symbols named `()` (`Opts#()(number)`); construct
//!   signatures surface as TypeDoc `constructor` children (`Constructor`, `ext.construct_signature`).
//!   Index signatures are `Other` symbols named `[k: string]` (`Opts#[string]`). Id collisions
//!   get a `~N` suffix. TypeDoc numeric ids and `__type` names never reach an id.
//! - `export { X as Y }` references become a symbol named `Y` copied from the target (members
//!   are not duplicated, they live under the target) with `ext.reexport_of`. `export *` is
//!   already flattened by TypeDoc. Namespaces and modules are `Other` with `ext.ts_kind`.
//! - Types are rendered to text from TypeDoc's node tree (the same text is used inside ids)
//!   and `args` are filled for references, arrays, unions, intersections and tuples. Origin:
//!   a type parameter in scope (TypeDoc `refersToTypeParameter`) is `TypeParam`; an id found in
//!   the dump is `Internal` with `target`; a symbol of this package that the dump leaves out
//!   (subset dumps) is `Internal` without `target`; TypeScript lib types `Builtin`; other
//!   packages `External`; otherwise `Unknown`. Unknown type node kinds are recorded in `unresolved`.
//! - Visibility is `Public` unless flagged private/protected. `@deprecated` and `@internal`
//!   come from comment tags; every modifier tag is also kept in `annotations`; other block
//!   tags go to `ext.tags`. Inherited members are kept, with `ext.inherited_from`.
//! - Known losses: a rest element in a named tuple is indistinguishable from an array element
//!   in TypeDoc's output; a parameter with a default value is reported `optional`.

use crate::model::*;
use anyhow::{Context, Result, bail};
use scraper::{ElementRef, Html, Selector};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

const SUPPORTED_MAJOR: u64 = 2;

const NAMESPACE: u64 = 4;
const MODULE: u64 = 2;
const ENUM: u64 = 8;
const ENUM_MEMBER: u64 = 16;
const VARIABLE: u64 = 32;
const FUNCTION: u64 = 64;
const CLASS: u64 = 128;
const INTERFACE: u64 = 256;
const CONSTRUCTOR: u64 = 512;
const PROPERTY: u64 = 1024;
const METHOD: u64 = 2048;
const CONSTRUCTOR_SIGNATURE: u64 = 16384;
const ACCESSOR: u64 = 262144;
const TYPE_ALIAS: u64 = 2097152;
const REFERENCE: u64 = 4194304;

const KNOWN_TYPES: &[&str] = &[
    "intrinsic",
    "literal",
    "reference",
    "array",
    "union",
    "intersection",
    "tuple",
    "namedTupleMember",
    "optional",
    "rest",
    "reflection",
    "conditional",
    "mapped",
    "indexedAccess",
    "typeOperator",
    "templateLiteral",
    "predicate",
    "query",
    "inferred",
    "unknown",
];

/// Convert TypeDoc JSON output into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let root: Value = serde_json::from_str(input).context("input is not valid JSON")?;
    if !root.is_object() {
        bail!("TypeDoc output must be a JSON object");
    }
    let version =
        st(&root, "schemaVersion").context("missing `schemaVersion`: not TypeDoc JSON")?;
    let major: u64 = version
        .split('.')
        .next()
        .and_then(|m| m.parse().ok())
        .with_context(|| format!("unparseable schemaVersion `{version}`"))?;
    if major != SUPPORTED_MAJOR {
        bail!("unsupported TypeDoc schemaVersion `{version}` (supported major: {SUPPORTED_MAJOR})");
    }
    let package = st(&root, "packageName")
        .or_else(|| st(&root, "name"))
        .unwrap_or("")
        .to_string();

    let mut cx = Ctx {
        package: package.clone(),
        refl: HashMap::new(),
        sig: HashMap::new(),
        nodes: HashMap::new(),
        used: HashSet::new(),
        paths: HashSet::new(),
        out: vec![],
        unresolved: vec![],
        cur: None,
        known_files: known_files(&root),
    };
    for c in list(&root, "children") {
        cx.index(c, None);
    }
    for c in list(&root, "children") {
        cx.emit(c, None, true, None);
    }
    cx.out.sort_by(|a, b| a.id.cmp(&b.id));
    // The snapshot has no slot of its own: the project-level fields ride on the first symbol.
    if let (Some(first), Some(m)) = (cx.out.first_mut(), root.as_object()) {
        let rest: serde_json::Map<String, Value> = m
            .iter()
            .filter(|(k, _)| k.as_str() != "children")
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        first.ext.insert("typedoc_root".into(), Value::Object(rest));
    }
    cx.unresolved
        .sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "typescript".into(),
        package,
        source: SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: Some(version.to_string()),
        },
        symbols: cx.out,
        unresolved: cx.unresolved,
    })
}

// ---------- JSON helpers ----------

fn known_files(root: &Value) -> Vec<String> {
    let mut v: Vec<String> = root
        .get("symbolIdMap")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|m| m.values())
        .filter_map(|e| st(e, "packagePath"))
        .map(String::from)
        .collect();
    if let Some(e) = root
        .get("files")
        .and_then(|f| f.get("entries"))
        .and_then(Value::as_object)
    {
        v.extend(e.values().filter_map(Value::as_str).map(String::from));
    }
    v.retain(|p| !p.is_empty());
    v.sort();
    v.dedup();
    v
}

fn st<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}
fn kind_of(v: &Value) -> u64 {
    v.get("kind").and_then(Value::as_u64).unwrap_or(0)
}
fn id_of(v: &Value) -> Option<i64> {
    v.get("id").and_then(Value::as_i64)
}
fn flag(v: &Value, k: &str) -> bool {
    v.get("flags")
        .and_then(|f| f.get(k))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}
fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}
fn name_of(v: &Value) -> &str {
    st(v, "name").unwrap_or("")
}

// ---------- pure type rendering (also used inside ids) ----------

fn lit(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => serde_json::to_string(s).unwrap_or_default(),
        Some(Value::Null) | None => "null".into(),
        Some(Value::Object(o)) => {
            let neg = o.get("negative").and_then(Value::as_bool).unwrap_or(false);
            let n = o.get("value").and_then(Value::as_str).unwrap_or("0");
            format!("{}{n}n", if neg { "-" } else { "" })
        }
        Some(other) => other.to_string(),
    }
}

fn is_fn_type(v: &Value) -> bool {
    if st(v, "type") != Some("reflection") {
        return false;
    }
    let d = v.get("declaration").unwrap_or(&Value::Null);
    list(d, "signatures").len() == 1
        && list(d, "children").is_empty()
        && list(d, "indexSignatures").is_empty()
}
fn ty_is(v: &Value, kinds: &[&str]) -> bool {
    st(v, "type").is_some_and(|t| kinds.contains(&t))
}
fn paren_postfix(v: &Value) -> bool {
    is_fn_type(v)
        || ty_is(
            v,
            &[
                "union",
                "intersection",
                "conditional",
                "typeOperator",
                "inferred",
                "optional",
                "rest",
            ],
        )
}
fn paren_union(v: &Value) -> bool {
    is_fn_type(v) || ty_is(v, &["conditional"])
}
fn paren_inter(v: &Value) -> bool {
    is_fn_type(v) || ty_is(v, &["conditional", "union"])
}
fn paren_operand(v: &Value) -> bool {
    is_fn_type(v) || ty_is(v, &["conditional", "union", "intersection"])
}
fn wrap(v: Option<&Value>, need: fn(&Value) -> bool) -> String {
    let Some(v) = v else { return "unknown".into() };
    let t = tt(v);
    if need(v) { format!("({t})") } else { t }
}

fn tt(v: &Value) -> String {
    let join = |k: &str, sep: &str, need: fn(&Value) -> bool| {
        list(v, k)
            .iter()
            .map(|t| wrap(Some(t), need))
            .collect::<Vec<_>>()
            .join(sep)
    };
    match st(v, "type").unwrap_or("") {
        "intrinsic" => name_of(v).to_string(),
        "literal" => lit(v.get("value")),
        "reference" => {
            let mut s = name_of(v).to_string();
            let a = list(v, "typeArguments");
            if !a.is_empty() {
                s += &format!("<{}>", a.iter().map(tt).collect::<Vec<_>>().join(", "));
            }
            s
        }
        "array" => format!("{}[]", wrap(v.get("elementType"), paren_postfix)),
        "union" => join("types", " | ", paren_union),
        "intersection" => join("types", " & ", paren_inter),
        "tuple" => format!(
            "[{}]",
            list(v, "elements")
                .iter()
                .map(tt)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        "namedTupleMember" => format!(
            "{}{}: {}",
            name_of(v),
            if v.get("isOptional")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                "?"
            } else {
                ""
            },
            v.get("element").map(tt).unwrap_or_default()
        ),
        "optional" => format!("{}?", wrap(v.get("elementType"), paren_postfix)),
        "rest" => format!("...{}", v.get("elementType").map(tt).unwrap_or_default()),
        "reflection" => decl_text(v.get("declaration").unwrap_or(&Value::Null)),
        "conditional" => format!(
            "{} extends {} ? {} : {}",
            wrap(v.get("checkType"), paren_union),
            wrap(v.get("extendsType"), paren_union),
            v.get("trueType").map(tt).unwrap_or_default(),
            v.get("falseType").map(tt).unwrap_or_default()
        ),
        "mapped" => {
            let ro = match st(v, "readonlyModifier") {
                Some("+") => "readonly ",
                Some("-") => "-readonly ",
                _ => "",
            };
            let opt = match st(v, "optionalModifier") {
                Some("+") => "?",
                Some("-") => "-?",
                _ => "",
            };
            let as_ = v
                .get("nameType")
                .map(|n| format!(" as {}", tt(n)))
                .unwrap_or_default();
            format!(
                "{{ {ro}[{} in {}{as_}]{opt}: {} }}",
                st(v, "parameter").unwrap_or("K"),
                v.get("parameterType").map(tt).unwrap_or_default(),
                v.get("templateType").map(tt).unwrap_or_default()
            )
        }
        "indexedAccess" => format!(
            "{}[{}]",
            wrap(v.get("objectType"), paren_postfix),
            v.get("indexType").map(tt).unwrap_or_default()
        ),
        "typeOperator" => format!(
            "{} {}",
            st(v, "operator").unwrap_or(""),
            wrap(v.get("target"), paren_operand)
        ),
        "templateLiteral" => {
            let mut s = format!("`{}", st(v, "head").unwrap_or(""));
            for pair in list(v, "tail") {
                let p = pair.as_array().map(Vec::as_slice).unwrap_or(&[]);
                s += &format!(
                    "${{{}}}{}",
                    p.first().map(tt).unwrap_or_default(),
                    p.get(1).and_then(Value::as_str).unwrap_or("")
                );
            }
            s + "`"
        }
        "predicate" => {
            let asserts = v.get("asserts").and_then(Value::as_bool).unwrap_or(false);
            let mut s = if asserts {
                "asserts ".to_string()
            } else {
                String::new()
            };
            s += name_of(v);
            if let Some(t) = v.get("targetType") {
                s += &format!(" is {}", tt(t));
            }
            s
        }
        "query" => format!("typeof {}", v.get("queryType").map(tt).unwrap_or_default()),
        "inferred" => {
            let mut s = format!("infer {}", name_of(v));
            if let Some(c) = v.get("constraint") {
                s += &format!(" extends {}", tt(c));
            }
            s
        }
        _ => st(v, "name").unwrap_or("unknown").to_string(),
    }
}

fn decl_text(d: &Value) -> String {
    let sigs = list(d, "signatures");
    let children = list(d, "children");
    let idx = list(d, "indexSignatures");
    if children.is_empty() && idx.is_empty() {
        return match sigs.len() {
            0 => "{}".into(),
            1 => sig_text(&sigs[0], true),
            _ => obj_text(sigs.iter().map(|s| sig_text(s, false)).collect()),
        };
    }
    let mut parts = vec![];
    for c in children {
        let ro = if flag(c, "isReadonly") {
            "readonly "
        } else {
            ""
        };
        let opt = if flag(c, "isOptional") { "?" } else { "" };
        let n = name_of(c);
        if !list(c, "signatures").is_empty() {
            for s in list(c, "signatures") {
                parts.push(format!("{n}{opt}{}", sig_text(s, false)));
            }
        } else if c.get("getSignature").is_some() || c.get("setSignature").is_some() {
            if let Some(g) = c.get("getSignature") {
                parts.push(format!("get {n}{}", sig_text(g, false)));
            }
            if let Some(s) = c.get("setSignature") {
                parts.push(format!("set {n}{}", sig_text(s, false)));
            }
        } else {
            parts.push(format!(
                "{ro}{n}{opt}: {}",
                c.get("type").map(tt).unwrap_or_else(|| "any".into())
            ));
        }
    }
    parts.extend(sigs.iter().map(|s| sig_text(s, false)));
    parts.extend(idx.iter().map(index_text));
    obj_text(parts)
}
fn obj_text(parts: Vec<String>) -> String {
    format!("{{ {} }}", parts.join("; "))
}
fn index_text(s: &Value) -> String {
    format!(
        "[{}]: {}",
        params_text(s),
        s.get("type").map(tt).unwrap_or_else(|| "any".into())
    )
}
fn tparams_text(sig: &Value) -> String {
    let tps = list(sig, "typeParameters");
    if tps.is_empty() {
        return String::new();
    }
    let items: Vec<String> = tps
        .iter()
        .map(|p| {
            let mut s = st(p, "varianceModifier")
                .map(|m| format!("{m} "))
                .unwrap_or_default();
            s += name_of(p);
            if let Some(t) = p.get("type") {
                s += &format!(" extends {}", tt(t));
            }
            if let Some(d) = p.get("default") {
                s += &format!(" = {}", tt(d));
            }
            s
        })
        .collect();
    format!("<{}>", items.join(", "))
}
fn params_text(sig: &Value) -> String {
    list(sig, "parameters")
        .iter()
        .map(|p| {
            let rest = if flag(p, "isRest") { "..." } else { "" };
            let opt = if flag(p, "isOptional") || p.get("defaultValue").is_some() {
                "?"
            } else {
                ""
            };
            match p.get("type") {
                Some(t) => format!("{rest}{}{opt}: {}", name_of(p), tt(t)),
                None => format!("{rest}{}{opt}", name_of(p)),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}
fn sig_text(sig: &Value, arrow: bool) -> String {
    let new = if kind_of(sig) == CONSTRUCTOR_SIGNATURE {
        "new "
    } else {
        ""
    };
    let ret = sig.get("type").map(tt).unwrap_or_else(|| "void".into());
    format!(
        "{new}{}({}){}{ret}",
        tparams_text(sig),
        params_text(sig),
        if arrow { " => " } else { ": " }
    )
}

/// Parameter types joined for ids, e.g. `string,number,...string`.
fn param_key(sig: &Value) -> String {
    list(sig, "parameters")
        .iter()
        .map(|p| {
            let rest = if flag(p, "isRest") { "..." } else { "" };
            let t = p.get("type").map(tt).unwrap_or_else(|| "any".into());
            format!("{rest}{}", t.replace(' ', ""))
        })
        .collect::<Vec<_>>()
        .join(",")
}
fn callable_id(path: &str, sig: &Value) -> String {
    format!("{path}({})", param_key(sig))
}

fn comment_text(parts: &Value) -> String {
    parts
        .as_array()
        .map(|a| a.iter().filter_map(|p| st(p, "text")).collect::<String>())
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn scan_unknown(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            if let Some(Value::String(t)) = o.get("type")
                && !KNOWN_TYPES.contains(&t.as_str())
            {
                out.push(t.clone());
            }
            o.values().for_each(|x| scan_unknown(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| scan_unknown(x, out)),
        _ => {}
    }
}

fn child_path(parent: Option<(&str, u64)>, name: &str, node: &Value) -> String {
    match parent {
        None => name.to_string(),
        Some((p, pk)) => {
            let inst = matches!(pk, CLASS | INTERFACE) && !flag(node, "isStatic");
            format!("{p}{}{name}", if inst { '#' } else { '.' })
        }
    }
}

// ---------- conversion context ----------

struct Ctx<'a> {
    package: String,
    /// reflection id -> symbol id (first signature for callables)
    refl: HashMap<i64, String>,
    /// signature id -> symbol id
    sig: HashMap<i64, String>,
    nodes: HashMap<i64, &'a Value>,
    used: HashSet<String>,
    /// ids of non-callable symbols, for resolving `qualifiedName` targets
    paths: HashSet<String>,
    out: Vec<Symbol>,
    unresolved: Vec<Unresolved>,
    cur: Option<String>,
    /// Repo-relative source paths TypeDoc recorded (`symbolIdMap`, `files`).
    known_files: Vec<String>,
}

impl<'a> Ctx<'a> {
    fn unique(&mut self, id: String) -> String {
        if self.used.insert(id.clone()) {
            return id;
        }
        (2..)
            .map(|n| format!("{id}~{n}"))
            .find(|c| self.used.insert(c.clone()))
            .unwrap_or(id)
    }

    /// Pass 1: assign stable ids to every reflection and signature.
    fn index(&mut self, node: &'a Value, parent: Option<(&str, u64)>) {
        let k = kind_of(node);
        if !matches!(
            k,
            MODULE
                | NAMESPACE
                | ENUM
                | ENUM_MEMBER
                | VARIABLE
                | FUNCTION
                | CLASS
                | INTERFACE
                | CONSTRUCTOR
                | PROPERTY
                | METHOD
                | ACCESSOR
                | TYPE_ALIAS
        ) {
            return;
        }
        if let Some(i) = id_of(node) {
            self.nodes.insert(i, node);
        }
        let path = child_path(parent, name_of(node), node);
        let sigs = list(node, "signatures");
        let uid;
        if matches!(k, FUNCTION | METHOD | CONSTRUCTOR) && !sigs.is_empty() {
            let mut first = None;
            for s in sigs {
                let sid = self.unique(callable_id(&path, s));
                first.get_or_insert_with(|| sid.clone());
                if let Some(i) = id_of(s) {
                    self.sig.insert(i, sid);
                }
            }
            uid = first.unwrap_or(path);
            if let Some(i) = id_of(node) {
                self.refl.insert(i, uid.clone());
            }
        } else {
            uid = self.unique(path);
            self.paths.insert(uid.clone());
            if let Some(i) = id_of(node) {
                self.refl.insert(i, uid.clone());
            }
            for key in ["getSignature", "setSignature"] {
                if let Some(i) = node.get(key).and_then(id_of) {
                    self.sig.insert(i, uid.clone());
                }
            }
            if matches!(k, CLASS | INTERFACE) {
                for s in sigs {
                    let sid = self.unique(callable_id(&format!("{uid}#()"), s));
                    if let Some(i) = id_of(s) {
                        self.sig.insert(i, sid);
                    }
                }
                for s in list(node, "indexSignatures") {
                    let sid = self.unique(format!("{uid}#[{}]", param_key(s)));
                    if let Some(i) = id_of(s) {
                        self.sig.insert(i, sid);
                    }
                }
            }
        }
        for c in list(node, "children") {
            self.index(c, Some((&uid, k)));
        }
    }

    // ----- types -----

    fn label(&self, v: &Value) -> String {
        if let Some(t) = v.get("target").and_then(Value::as_i64)
            && let Some(id) = self.sig.get(&t).or_else(|| self.refl.get(&t))
        {
            return id.clone();
        }
        name_of(v).to_string()
    }

    fn origin(&self, v: &Value) -> (Origin, Option<String>) {
        if v.get("refersToTypeParameter")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return (Origin::TypeParam, None);
        }
        match v.get("target") {
            Some(Value::Number(n)) => {
                if let Some(id) = n.as_i64().and_then(|i| self.refl.get(&i)) {
                    return (Origin::Internal, Some(id.clone()));
                }
            }
            Some(Value::Object(o)) => {
                let pkg = o.get("packageName").and_then(Value::as_str).unwrap_or("");
                let path = o.get("packagePath").and_then(Value::as_str).unwrap_or("");
                let q = o.get("qualifiedName").and_then(Value::as_str).unwrap_or("");
                if pkg == "typescript" || path.starts_with("lib/lib.") {
                    return (Origin::Builtin, None);
                }
                if pkg == self.package {
                    return (Origin::Internal, self.paths.get(q).cloned());
                }
                if !pkg.is_empty() {
                    return (Origin::External, None);
                }
                // No package name but a module path inside the project: the package's own module.
                if !path.is_empty() && !path.contains("node_modules") {
                    return (Origin::Internal, None);
                }
            }
            _ => {}
        }
        match st(v, "package") {
            Some("typescript") => (Origin::Builtin, None),
            Some(p) if p == self.package => (Origin::Internal, None),
            Some(_) => (Origin::External, None),
            // TypeDoc numbers are reflections of this project; a missing one is an own symbol
            // that the dump leaves out.
            None if matches!(v.get("target"), Some(Value::Number(n)) if n.as_i64().is_some_and(|i| i >= 0)) => {
                (Origin::Internal, None)
            }
            None => (Origin::Unknown, None),
        }
    }

    fn tr(&mut self, v: &Value) -> TypeRef {
        let mut bad = vec![];
        scan_unknown(v, &mut bad);
        for t in bad {
            self.unresolved.push(Unresolved {
                symbol: self.cur.clone(),
                reason: format!("unknown TypeDoc type node `{t}`"),
            });
        }
        self.tr_inner(v)
    }

    fn tr_inner(&self, v: &Value) -> TypeRef {
        let mut t = TypeRef::text(tt(v));
        let kids = |k: &str| {
            list(v, k)
                .iter()
                .map(|x| self.tr_inner(x))
                .collect::<Vec<_>>()
        };
        match st(v, "type").unwrap_or("") {
            "intrinsic" | "literal" => t.origin = Origin::Builtin,
            "reference" => {
                (t.origin, t.target) = self.origin(v);
                t.args = kids("typeArguments");
            }
            "array" => {
                t.origin = Origin::Builtin;
                t.args = v
                    .get("elementType")
                    .map(|e| vec![self.tr_inner(e)])
                    .unwrap_or_default();
            }
            "union" => {
                t.args = kids("types");
                if list(v, "types").iter().any(|m| {
                    matches!(
                        (st(m, "type"), st(m, "name")),
                        (Some("intrinsic"), Some("null" | "undefined"))
                    )
                }) {
                    t.nullable = Some(true);
                }
            }
            "intersection" => t.args = kids("types"),
            "tuple" => {
                t.args = list(v, "elements")
                    .iter()
                    .map(|e| self.tr_inner(e.get("element").unwrap_or(e)))
                    .collect();
            }
            _ => {}
        }
        t
    }

    fn tparams(&mut self, owner: &Value) -> Vec<TypeParam> {
        list(owner, "typeParameters")
            .iter()
            .map(|p| TypeParam {
                name: name_of(p).to_string(),
                bounds: p.get("type").map(|t| vec![self.tr(t)]).unwrap_or_default(),
                variance: st(p, "varianceModifier").map(String::from),
                default: p.get("default").map(|d| self.tr(d)),
            })
            .collect()
    }

    fn signature(&mut self, sig: &Value) -> Signature {
        let params = list(sig, "parameters")
            .iter()
            .map(|p| Param {
                name: name_of(p).to_string(),
                kind: if flag(p, "isRest") {
                    ParamKind::Variadic
                } else {
                    ParamKind::Positional
                },
                ty: p.get("type").map(|t| self.tr(t)),
                optional: flag(p, "isOptional") || p.get("defaultValue").is_some(),
                default: st(p, "defaultValue").map(String::from),
            })
            .collect();
        Signature {
            params,
            returns: sig.get("type").map(|t| self.tr(t)),
            throws: vec![],
        }
    }

    /// TypeDoc's `fileName` is relative to its entry-point directory (`index.ts`); the
    /// repo-relative spelling (`src/index.ts`) is recovered from the paths it also records.
    fn repo_path(&self, file: &str) -> String {
        let f = file.replace('\\', "/");
        let f = f.trim_start_matches("./");
        let tail = format!("/{f}");
        self.known_files
            .iter()
            .find(|p| p.as_str() == f || p.ends_with(&tail))
            .cloned()
            .unwrap_or_else(|| f.to_string())
    }

    // ----- symbols -----

    fn base(
        &self,
        id: String,
        kind: Kind,
        name: &str,
        parent: Option<&str>,
        node: &Value,
        sig: Option<&Value>,
    ) -> Symbol {
        let mut s = Symbol::new(id, kind, name);
        s.parent = parent.map(String::from);
        let f = |k: &str| flag(node, k) || sig.is_some_and(|x| flag(x, k));
        s.visibility = if f("isPrivate") {
            Visibility::Private
        } else if f("isProtected") {
            Visibility::Protected
        } else {
            Visibility::Public
        };
        for (fl, m) in [
            ("isStatic", "static"),
            ("isAbstract", "abstract"),
            ("isReadonly", "readonly"),
            ("isOptional", "optional"),
        ] {
            if f(fl) {
                s.modifiers.push(m.into());
            }
        }
        if kind == Kind::Enum && f("isConst") {
            s.modifiers.push("const".into());
        }
        if let Some(file) = node
            .get("sources")
            .and_then(|x| x.get(0))
            .and_then(|x| st(x, "fileName"))
        {
            s.ext.insert("file".into(), json!(file));
        }
        let src = [Some(node), sig]
            .into_iter()
            .flatten()
            .filter_map(|n| n.get("sources").and_then(|x| x.get(0)))
            .find(|x| st(x, "fileName").is_some());
        if let Some(src) = src {
            let line = src.get("line").and_then(Value::as_u64).unwrap_or(0);
            s.location = Some(Location {
                file: self.repo_path(st(src, "fileName").unwrap_or("")),
                line: u32::try_from(line).unwrap_or(0),
            });
        }
        for (key, ext) in [
            ("inheritedFrom", "inherited_from"),
            ("overwrites", "overwrites"),
            ("implementationOf", "implementation_of"),
        ] {
            if let Some(l) = sig.and_then(|x| x.get(key)).or_else(|| node.get(key)) {
                s.ext.insert(ext.into(), json!(self.label(l)));
            }
        }
        if let Some(by) = node.get("extendedBy") {
            let names: Vec<String> = by
                .as_array()
                .map(|a| a.iter().map(|x| self.label(x)).collect())
                .unwrap_or_default();
            s.ext.insert("extended_by".into(), json!(names));
        }
        s
    }

    /// Keep every raw TypeDoc field of `node` (except `children`, which become symbols) in
    /// `ext` under its TypeDoc name. With `sig`, only that signature is kept from `signatures`.
    fn raw(s: &mut Symbol, node: &Value, sig: Option<&Value>) {
        let Some(m) = node.as_object() else { return };
        // Visibility enum loses the original flag spelling; keep it as written.
        let vis: Vec<&str> = [
            ("isPrivate", "private"),
            ("isProtected", "protected"),
            ("isPublic", "public"),
        ]
        .iter()
        .filter(|(f, _)| flag(node, f))
        .map(|(_, n)| *n)
        .collect();
        if !vis.is_empty() {
            s.ext.insert("flag_visibility".into(), json!(vis));
        }
        for (k, v) in m {
            if k == "children" || (k == "signatures" && sig.is_some()) {
                continue;
            }
            s.ext.entry(k.clone()).or_insert_with(|| v.clone());
        }
        if let Some(sg) = sig {
            s.ext.insert("signatures".into(), json!([sg]));
        }
    }

    fn comment(&self, s: &mut Symbol, c: Option<&Value>) {
        let Some(c) = c else { return };
        let docs = comment_text(c.get("summary").unwrap_or(&Value::Null));
        if !docs.is_empty() {
            s.docs = Some(docs);
        }
        let mut tags = serde_json::Map::new();
        for b in list(c, "blockTags") {
            let tag = st(b, "tag").unwrap_or("");
            let text = comment_text(b.get("content").unwrap_or(&Value::Null));
            if tag == "@deprecated" {
                s.deprecated = Some(Deprecation {
                    message: (!text.is_empty()).then_some(text),
                    since: None,
                    for_removal: false,
                });
            } else {
                tags.insert(tag.to_string(), json!(text));
            }
        }
        if !tags.is_empty() {
            s.ext.insert("tags".into(), Value::Object(tags));
        }
        for m in list(c, "modifierTags").iter().filter_map(Value::as_str) {
            if m == "@internal" {
                s.internal = true;
            }
            if !s.annotations.iter().any(|a| a == m) {
                s.annotations.push(m.to_string());
            }
        }
    }

    fn set_value(&self, s: &mut Symbol, node: &Value) {
        match st(node, "defaultValue") {
            Some("...") => {
                s.ext.insert("value_elided".into(), json!(true));
            }
            Some(v) => s.value = Some(v.to_string()),
            None => {}
        }
    }

    /// Pass 2: build symbols. `members` is false for re-export stubs; `alias` renames the node.
    fn emit(
        &mut self,
        node: &'a Value,
        parent: Option<(&str, u64)>,
        members: bool,
        alias: Option<&str>,
    ) {
        let k = kind_of(node);
        let is_alias = alias.is_some();
        let name = alias.unwrap_or_else(|| name_of(node));
        if k == REFERENCE {
            return self.emit_reference(node, parent, name);
        }
        let path = child_path(parent, name, node);
        let pid = parent.map(|p| p.0);
        let mut uid = path.clone();
        self.cur = Some(path.clone());
        match k {
            FUNCTION | METHOD | CONSTRUCTOR => {
                let kind = match k {
                    FUNCTION => Kind::Function,
                    METHOD => Kind::Method,
                    _ => Kind::Constructor,
                };
                let sigs = list(node, "signatures");
                if sigs.is_empty() {
                    let id = self.id_for(node, &path, is_alias);
                    uid = id.clone();
                    let mut s = self.base(id, kind, name, pid, node, None);
                    Self::raw(&mut s, node, None);
                    self.comment(&mut s, node.get("comment"));
                    self.out.push(s);
                }
                for sg in sigs {
                    let id = if is_alias {
                        self.unique(callable_id(&path, sg))
                    } else {
                        id_of(sg)
                            .and_then(|i| self.sig.get(&i).cloned())
                            .unwrap_or_else(|| callable_id(&path, sg))
                    };
                    uid = id.clone();
                    self.cur = Some(id.clone());
                    let mut s = self.base(id, kind, name, pid, node, Some(sg));
                    Self::raw(&mut s, node, Some(sg));
                    self.comment(&mut s, node.get("comment"));
                    self.comment(&mut s, sg.get("comment"));
                    s.type_params = self.tparams(sg);
                    s.signature = Some(self.signature(sg));
                    if k == CONSTRUCTOR && parent.is_some_and(|p| p.1 == INTERFACE) {
                        s.ext.insert("construct_signature".into(), json!(true));
                    }
                    self.out.push(s);
                }
            }
            ACCESSOR => {
                let id = self.id_for(node, &path, is_alias);
                uid = id.clone();
                self.cur = Some(id.clone());
                let (g, st_) = (node.get("getSignature"), node.get("setSignature"));
                let mut s = self.base(id, Kind::Property, name, pid, node, g.or(st_));
                Self::raw(&mut s, node, None);
                for c in [
                    node.get("comment"),
                    g.and_then(|x| x.get("comment")),
                    st_.and_then(|x| x.get("comment")),
                ] {
                    self.comment(&mut s, c);
                }
                let ty = g.and_then(|x| x.get("type")).or_else(|| {
                    st_.and_then(|x| list(x, "parameters").first())
                        .and_then(|p| p.get("type"))
                });
                s.ty = ty.map(|t| self.tr(t));
                if st_.is_none() && !s.modifiers.iter().any(|m| m == "readonly") {
                    s.modifiers.push("readonly".into());
                }
                let acc = match (g.is_some(), st_.is_some()) {
                    (true, true) => "get/set",
                    (true, false) => "get",
                    _ => "set",
                };
                s.ext.insert("accessor".into(), json!(acc));
                self.out.push(s);
            }
            _ => {
                let id = self.id_for(node, &path, is_alias);
                uid = id.clone();
                self.cur = Some(id.clone());
                let kind = match k {
                    MODULE | NAMESPACE => Kind::Other,
                    ENUM => Kind::Enum,
                    ENUM_MEMBER => Kind::EnumCase,
                    VARIABLE if flag(node, "isConst") => Kind::Constant,
                    VARIABLE => Kind::Variable,
                    CLASS => Kind::Class,
                    INTERFACE => Kind::Interface,
                    PROPERTY => Kind::Property,
                    TYPE_ALIAS => Kind::TypeAlias,
                    _ => {
                        self.unresolved.push(Unresolved {
                            symbol: Some(id),
                            reason: format!("unsupported TypeDoc reflection kind {k}"),
                        });
                        return;
                    }
                };
                let mut s = self.base(id, kind, name, pid, node, None);
                Self::raw(&mut s, node, None);
                self.comment(&mut s, node.get("comment"));
                if matches!(k, MODULE | NAMESPACE) {
                    s.ext.insert(
                        "ts_kind".into(),
                        json!(if k == MODULE { "module" } else { "namespace" }),
                    );
                }
                s.type_params = self.tparams(node);
                for (key, rel) in [
                    ("extendedTypes", "extends"),
                    ("implementedTypes", "implements"),
                ] {
                    for t in list(node, key) {
                        let ty = self.tr(t);
                        s.supertypes.push(Supertype {
                            relation: rel.into(),
                            ty,
                        });
                    }
                }
                if k == ENUM_MEMBER {
                    s.value = node
                        .get("type")
                        .map(tt)
                        .or_else(|| st(node, "defaultValue").map(String::from));
                } else if matches!(k, VARIABLE | PROPERTY | TYPE_ALIAS) {
                    s.ty = node.get("type").map(|t| self.tr(t));
                    if k != TYPE_ALIAS {
                        self.set_value(&mut s, node);
                    }
                }
                self.out.push(s);
            }
        }
        if members {
            self.emit_members(node, k, &uid);
            for c in list(node, "children") {
                self.emit(c, Some((&uid, k)), true, None);
            }
        }
        self.cur = None;
    }

    fn id_for(&mut self, node: &Value, path: &str, is_alias: bool) -> String {
        if is_alias {
            return self.unique(path.to_string());
        }
        id_of(node)
            .and_then(|i| self.refl.get(&i).cloned())
            .unwrap_or_else(|| path.to_string())
    }

    /// Call signatures and index signatures declared on a class/interface.
    fn emit_members(&mut self, node: &Value, k: u64, uid: &str) {
        if !matches!(k, CLASS | INTERFACE) {
            return;
        }
        for sg in list(node, "signatures") {
            let id = id_of(sg)
                .and_then(|i| self.sig.get(&i).cloned())
                .unwrap_or_else(|| callable_id(&format!("{uid}#()"), sg));
            self.cur = Some(id.clone());
            let (kind, name) = if kind_of(sg) == CONSTRUCTOR_SIGNATURE {
                (Kind::Constructor, "new()")
            } else {
                (Kind::Method, "()")
            };
            let mut s = self.base(id, kind, name, Some(uid), node, Some(sg));
            s.modifiers.retain(|m| m != "abstract");
            if let Some(m) = sg.as_object() {
                for (k, v) in m {
                    s.ext.entry(k.clone()).or_insert_with(|| v.clone());
                }
            }
            self.comment(&mut s, sg.get("comment"));
            s.type_params = self.tparams(sg);
            s.signature = Some(self.signature(sg));
            s.ext.insert("call_signature".into(), json!(true));
            self.out.push(s);
        }
        for sg in list(node, "indexSignatures") {
            let id = id_of(sg)
                .and_then(|i| self.sig.get(&i).cloned())
                .unwrap_or_else(|| format!("{uid}#[{}]", param_key(sg)));
            self.cur = Some(id.clone());
            let mut s = self.base(
                id,
                Kind::Other,
                &format!("[{}]", params_text(sg)),
                Some(uid),
                sg,
                None,
            );
            Self::raw(&mut s, sg, None);
            self.comment(&mut s, sg.get("comment"));
            s.ty = sg.get("type").map(|t| self.tr(t));
            s.ext.insert("ts_kind".into(), json!("index_signature"));
            self.out.push(s);
        }
    }

    fn emit_reference(&mut self, node: &'a Value, parent: Option<(&str, u64)>, name: &str) {
        let target = node
            .get("target")
            .and_then(Value::as_i64)
            .and_then(|t| self.nodes.get(&t).copied());
        let Some(t) = target else {
            let path = child_path(parent, name, node);
            self.unresolved.push(Unresolved {
                symbol: Some(path),
                reason: "re-export target not found in the dump".into(),
            });
            return;
        };
        let origin = node
            .get("target")
            .and_then(Value::as_i64)
            .and_then(|i| self.refl.get(&i).cloned());
        let start = self.out.len();
        self.emit(t, parent, false, Some(name));
        for s in &mut self.out[start..] {
            s.ext.insert("reference".into(), node.clone());
            s.ext.insert("reexport_of".into(), json!(origin));
        }
    }
}

// ---------- HTML input (`typedoc --html`) ----------
//
// The page directory TypeDoc writes for one entry point holds one page per declaration
// (`classes/`, `interfaces/`, `functions/`, `variables/`, `types/`, `enums/`, `modules/`). A
// page's breadcrumb names the namespace it sits in, its title names the kind, and its
// signature divs are parsed back into TypeScript-shaped signatures. Members come from the
// member sections of class, interface and enum pages. Ids follow the JSON path.

const KIND_WORDS: &[(&str, PageKind)] = &[
    ("Type Alias ", PageKind::TypeAlias),
    ("Class ", PageKind::Class),
    ("Interface ", PageKind::Interface),
    ("Enumeration ", PageKind::Enum),
    ("Function ", PageKind::Function),
    ("Variable ", PageKind::Variable),
    ("Namespace ", PageKind::Namespace),
    ("Module ", PageKind::Module),
];

/// Containers whose content is a member, not the page itself.
const MEMBER_SCOPES: &[&str] = &[
    "tsd-member",
    "tsd-member-group",
    "tsd-description",
    "tsd-signatures",
    "tsd-index-group",
    "tsd-hierarchy",
];

const K_GET: &str = "tsd-kind-get-signature";
const K_SET: &str = "tsd-kind-set-signature";
const K_CALL: &str = "tsd-kind-call-signature";
const K_CTOR: &str = "tsd-kind-constructor-signature";
const K_PROP: &str = "tsd-kind-property";
const K_ENUM: &str = "tsd-kind-enum-member";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PageKind {
    Class,
    Interface,
    Enum,
    Function,
    Variable,
    TypeAlias,
    Namespace,
    Module,
}

struct HtmlPage {
    doc: Html,
    kind: PageKind,
    name: String,
    /// Names above this declaration in the breadcrumb (its namespace or module).
    owner: Vec<String>,
    /// Symbol id of the declaration, `Ns.Name` for a namespace member.
    id: String,
    /// `<T extends X>` as printed after the name in the title.
    generics: Option<String>,
    is_abstract: bool,
    is_const: bool,
    /// Every tag label printed in the title (`Abstract`, `Const`, `Internal`...).
    labels: Vec<String>,
}

/// Parsed doc comment of one declaration or member.
#[derive(Default, Clone)]
struct HtmlDoc {
    docs: Option<String>,
    deprecated: Option<Deprecation>,
    internal: bool,
    annotations: Vec<String>,
}

#[derive(Default, Clone)]
struct HtmlSig {
    optional: bool,
    tparams: Option<String>,
    /// `None` for a property, variable or alias; `Some` for anything callable.
    params: Option<Vec<HtmlParam>>,
    /// Property/variable/alias type, or the return type of a callable.
    ty: Option<String>,
    value: Option<String>,
    /// Inside `[...]` of an index signature.
    index_key: Option<String>,
}

#[derive(Clone)]
struct HtmlParam {
    name: String,
    rest: bool,
    optional: bool,
    ty: Option<String>,
}

/// One signature of a member or function, with everything read from its container.
struct Entry {
    kind: Option<String>,
    sig: HtmlSig,
    doc: HtmlDoc,
    location: Option<Location>,
    relations: Vec<(&'static str, String)>,
    defaults: Vec<(String, String)>,
}

/// Where a symbol goes: its name, id base, owner and placement.
struct Slot {
    name: String,
    base: String,
    parent: Option<String>,
    visibility: Visibility,
    modifiers: Vec<String>,
}

struct HtmlCtx {
    known: HashSet<String>,
    used: HashSet<String>,
    out: Vec<Symbol>,
    unresolved: Vec<Unresolved>,
}

/// Convert the page directory of `typedoc --html` into a [`Snapshot`].
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let pages: Vec<HtmlPage> = pages.iter().filter_map(|t| read_page(t)).collect();
    if pages.is_empty() {
        bail!("no TypeDoc declaration page found; give the directory written by `typedoc --html`");
    }
    let package = pages
        .iter()
        .find_map(|p| one(p.doc.root_element(), "a.title"))
        .map(text_of)
        .filter(|t| t != "Documentation")
        .unwrap_or_default();
    let mut cx = HtmlCtx {
        known: pages.iter().map(|p| p.id.clone()).collect(),
        used: HashSet::new(),
        out: vec![],
        unresolved: vec![],
    };
    for p in &pages {
        cx.page(p);
    }
    cx.out.sort_by(|a, b| a.id.cmp(&b.id));
    cx.unresolved
        .sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "typescript".into(),
        package,
        source: SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: None,
        },
        symbols: cx.out,
        unresolved: cx.unresolved,
    })
}

fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

fn all<'a>(e: ElementRef<'a>, s: &str) -> Vec<ElementRef<'a>> {
    let selector = sel(s);
    e.select(&selector).collect()
}

fn one<'a>(e: ElementRef<'a>, s: &str) -> Option<ElementRef<'a>> {
    all(e, s).into_iter().next()
}

fn children<'a>(e: ElementRef<'a>, name: &str) -> Vec<ElementRef<'a>> {
    e.children()
        .filter_map(ElementRef::wrap)
        .filter(|c| c.value().name() == name)
        .collect()
}

fn first_child<'a>(e: ElementRef<'a>, name: &str, class: Option<&str>) -> Option<ElementRef<'a>> {
    e.children()
        .filter_map(ElementRef::wrap)
        .find(|c| c.value().name() == name && class.is_none_or(|k| has_class(c, k)))
}

fn has_class(e: &ElementRef, class: &str) -> bool {
    e.value().classes().any(|c| c == class)
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn text_of(e: ElementRef) -> String {
    collapse(&e.text().collect::<String>())
}

/// Text of `e` without the text of its child elements named in `skip`.
fn own_text(e: ElementRef, skip: &[&str]) -> String {
    let mut out = String::new();
    for child in e.children() {
        if let Some(t) = child.value().as_text() {
            out.push_str(t);
        } else if let Some(c) = ElementRef::wrap(child)
            && !skip.contains(&c.value().name())
        {
            out.push_str(&c.text().collect::<String>());
        }
    }
    collapse(&out)
}

/// Text of the `code.tsd-tag` labels directly inside `e` (`Optional`, `Static`, `Internal`...).
fn tag_texts(e: ElementRef) -> Vec<String> {
    children(e, "code")
        .into_iter()
        .filter(|c| has_class(c, "tsd-tag"))
        .map(text_of)
        .collect()
}

fn read_page(text: &str) -> Option<HtmlPage> {
    let doc = Html::parse_document(text);
    let root = doc.root_element();
    let h1 = one(root, "div.tsd-page-title h1")?;
    let title = own_text(h1, &["code"]);
    let (kind, rest) = KIND_WORDS
        .iter()
        .find_map(|(word, k)| title.strip_prefix(*word).map(|r| (*k, r)))?;
    let tags = tag_texts(h1);
    let mut crumbs: Vec<String> = all(root, "div.tsd-page-title ul.tsd-breadcrumb li")
        .into_iter()
        .map(text_of)
        .collect();
    let name = crumbs
        .pop()
        .unwrap_or_else(|| rest.split('<').next().unwrap_or("").trim().to_string());
    if name.is_empty() {
        return None;
    }
    let generics = rest
        .trim()
        .strip_prefix(name.as_str())
        .map(str::trim)
        .filter(|g| g.starts_with('<'))
        .map(str::to_string);
    let id = crumbs
        .iter()
        .chain(std::iter::once(&name))
        .cloned()
        .collect::<Vec<_>>()
        .join(".");
    Some(HtmlPage {
        doc,
        kind,
        name,
        owner: crumbs,
        id,
        generics,
        is_abstract: tags.iter().any(|t| t == "Abstract"),
        is_const: tags.iter().any(|t| t == "Const"),
        labels: tags,
    })
}

// ----- signature text -----

/// For each byte of `s`: true when it sits outside brackets and quotes. `=>` is not a bracket.
fn top_level(s: &str) -> Vec<bool> {
    let b = s.as_bytes();
    let mut top = vec![false; b.len()];
    let (mut depth, mut quote, mut i) = (0i32, None::<u8>, 0usize);
    while i < b.len() {
        let c = b[i];
        if let Some(q) = quote {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        top[i] = depth == 0;
        match c {
            b'"' | b'\'' | b'`' => quote = Some(c),
            b'(' | b'[' | b'{' | b'<' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'>' if i == 0 || b[i - 1] != b'=' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    top
}

fn split_top(s: &str, sep: u8) -> Vec<&str> {
    let top = top_level(s);
    let b = s.as_bytes();
    let mut parts = vec![];
    let mut start = 0;
    for i in 0..b.len() {
        if top[i] && b[i] == sep {
            parts.push(&s[start..i]);
            start = i + 1;
        }
    }
    parts.push(&s[start..]);
    parts
}

fn find_top(s: &str, pat: &str) -> Option<usize> {
    let top = top_level(s);
    let b = s.as_bytes();
    (0..b.len()).find(|&i| top[i] && b[i..].starts_with(pat.as_bytes()))
}

/// Index of the bracket that closes the one at `open`.
fn close_of(s: &str, open: usize) -> Option<usize> {
    let b = s.as_bytes();
    let (mut depth, mut quote, mut i) = (0i32, None::<u8>, open);
    while i < b.len() {
        let c = b[i];
        if let Some(q) = quote {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            b'"' | b'\'' | b'`' => quote = Some(c),
            b'(' | b'[' | b'{' | b'<' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b'>' if i == 0 || b[i - 1] != b'=' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Parses one signature as TypeDoc prints it: `name?<T>(a: X, b?: Y): Z`, `name: T = v`,
/// `[key: K]: V`, `get name(): T`, `new Name<T>(...): Name<T>`.
fn parse_sig(text: &str) -> HtmlSig {
    let mut t = text.trim();
    let mut sig = HtmlSig::default();
    if t.starts_with('[') {
        if let Some(c) = close_of(t, 0) {
            sig.index_key = Some(t[1..c].trim().to_string());
            sig.ty = t[c + 1..].trim_start().strip_prefix(':').map(collapse);
        }
        return sig;
    }
    for kw in ["get ", "set ", "new "] {
        if let Some(r) = t.strip_prefix(kw) {
            t = r;
            break;
        }
    }
    let end = t.find(['<', '(', ':', '?', '=', ' ']).unwrap_or(t.len());
    let mut rest = &t[end..];
    if let Some(r) = rest.strip_prefix('?') {
        sig.optional = true;
        rest = r;
    }
    if rest.starts_with('<')
        && let Some(c) = close_of(rest, 0)
    {
        sig.tparams = Some(rest[..=c].to_string());
        rest = &rest[c + 1..];
    }
    if rest.starts_with('(') {
        if let Some(c) = close_of(rest, 0) {
            sig.params = Some(parse_params(&rest[1..c]));
            sig.ty = rest[c + 1..].trim_start().strip_prefix(':').map(collapse);
        }
    } else if let Some(r) = rest.strip_prefix(':') {
        let r = r.trim_start();
        match find_top(r, " = ") {
            Some(i) => {
                sig.ty = Some(collapse(&r[..i]));
                sig.value = Some(collapse(&r[i + 3..]));
            }
            None => sig.ty = Some(collapse(r)),
        }
    }
    sig
}

fn parse_params(s: &str) -> Vec<HtmlParam> {
    split_top(s, b',')
        .into_iter()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (rest, p) = match p.strip_prefix("...") {
                Some(r) => (true, r),
                None => (false, p),
            };
            let end = p.find([':', '?']).unwrap_or(p.len());
            let after = &p[end..];
            let (optional, after) = match after.strip_prefix('?') {
                Some(r) => (true, r),
                None => (false, after),
            };
            HtmlParam {
                name: p[..end].trim().to_string(),
                rest,
                optional,
                ty: after.strip_prefix(':').map(collapse),
            }
        })
        .collect()
}

/// `<T extends X = Y, U>` into type parameters.
fn parse_tparams(text: &str) -> Vec<TypeParam> {
    let Some(inner) = text
        .trim()
        .strip_prefix('<')
        .and_then(|x| x.strip_suffix('>'))
    else {
        return vec![];
    };
    split_top(inner, b',')
        .into_iter()
        .filter_map(|item| {
            let item = item.trim();
            let item = item
                .strip_prefix("in ")
                .or_else(|| item.strip_prefix("out "))
                .or_else(|| item.strip_prefix("const "))
                .unwrap_or(item)
                .trim();
            let end = item
                .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
                .unwrap_or(item.len());
            if end == 0 {
                return None;
            }
            let mut rest = item[end..].trim();
            let mut bound = None;
            if let Some(r) = rest.strip_prefix("extends ") {
                let cut = find_top(r, " = ").unwrap_or(r.len());
                bound = Some(collapse(&r[..cut]));
                rest = r[cut..].trim();
            }
            Some(TypeParam {
                name: item[..end].to_string(),
                bounds: bound.map(|b| vec![TypeRef::text(b)]).unwrap_or_default(),
                variance: None,
                default: rest.strip_prefix('=').map(|d| TypeRef::text(collapse(d))),
            })
        })
        .collect()
}

fn type_ref(text: &str, scope: &[String]) -> TypeRef {
    let origin = if scope.iter().any(|s| s == text) {
        Origin::TypeParam
    } else {
        Origin::Unknown
    };
    TypeRef {
        text: text.to_string(),
        origin,
        target: None,
        args: vec![],
        nullable: None,
    }
}

// ----- doc comments, location, relations -----

fn in_member(e: &ElementRef) -> bool {
    e.ancestors()
        .filter_map(ElementRef::wrap)
        .any(|a| MEMBER_SCOPES.iter().any(|c| has_class(&a, c)))
}

/// The page's own doc comment blocks (not a member's).
fn page_comments(root: ElementRef) -> Vec<ElementRef> {
    all(root, "div.col-content div.tsd-comment.tsd-typography")
        .into_iter()
        .filter(|c| !in_member(c))
        .collect()
}

/// Direct `div.tsd-comment` blocks of a container. TypeDoc puts `@deprecated` in a block of its
/// own, after the Returns heading, so every block is read.
fn comment_blocks(container: ElementRef) -> Vec<ElementRef> {
    children(container, "div")
        .into_iter()
        .filter(|c| has_class(c, "tsd-comment"))
        .collect()
}

fn page_aside(root: ElementRef) -> Option<ElementRef> {
    all(root, "div.col-content aside.tsd-sources")
        .into_iter()
        .find(|c| !in_member(c))
}

/// The modifier tag (`@internal`, `@beta`, `@alpha`) a TypeDoc label stands for.
fn modifier_annotation(label: &str) -> Option<&'static str> {
    match label {
        "Internal" => Some("@internal"),
        "Alpha" => Some("@alpha"),
        "Beta" => Some("@beta"),
        _ => None,
    }
}

/// Reads doc comment blocks. `labels` are the modifier labels printed with the declaration
/// (`Internal`, `Beta`...): next to a member's description, or in a page title.
fn read_doc(comments: &[ElementRef], labels: &[String]) -> HtmlDoc {
    let mut doc = HtmlDoc::default();
    let mut parts = vec![];
    for c in comments {
        for child in c.children().filter_map(ElementRef::wrap) {
            if has_class(&child, "tsd-tag-deprecated") {
                doc.deprecated = Some(Deprecation {
                    message: one(child, "p").map(text_of).filter(|m| !m.is_empty()),
                    since: None,
                    for_removal: false,
                });
            } else if !child.value().classes().any(|k| k.starts_with("tsd-tag")) {
                let t = text_of(child);
                if !t.is_empty() {
                    parts.push(t);
                }
            }
        }
    }
    if !parts.is_empty() {
        doc.docs = Some(parts.join("\n\n"));
    }
    doc.annotations = labels
        .iter()
        .filter_map(|l| modifier_annotation(l))
        .map(str::to_string)
        .collect();
    doc.internal = doc.annotations.iter().any(|a| a == "@internal");
    doc
}

fn apply_doc(s: &mut Symbol, d: &HtmlDoc) {
    s.docs = d.docs.clone();
    s.deprecated = d.deprecated.clone();
    s.internal = d.internal;
    for a in &d.annotations {
        if !s.annotations.contains(a) {
            s.annotations.push(a.clone());
        }
    }
}

/// `Defined in index.ts:9` from a `aside.tsd-sources` list.
fn location_of(aside: ElementRef) -> Option<Location> {
    children(aside, "ul")
        .into_iter()
        .flat_map(|ul| children(ul, "li"))
        .find_map(|li| {
            let text = text_of(li);
            let rest = text.strip_prefix("Defined in ")?;
            let (file, line) = rest.rsplit_once(':')?;
            Some(Location {
                file: file.trim().replace('\\', "/"),
                line: line.trim().parse().ok()?,
            })
        })
}

/// `Inherited from`, `Overrides` and `Implementation of` notes of a member.
fn relation_notes(desc: ElementRef) -> Vec<(&'static str, String)> {
    let Some(aside) = first_child(desc, "aside", Some("tsd-sources")) else {
        return vec![];
    };
    children(aside, "p")
        .into_iter()
        .filter_map(|p| {
            let t = text_of(p);
            [
                ("Inherited from ", "inherited_from"),
                ("Overrides ", "overwrites"),
                ("Implementation of ", "implementation_of"),
            ]
            .into_iter()
            .find_map(|(pre, key)| {
                t.strip_prefix(pre)
                    .map(|r| (key, r.trim_end_matches('.').to_string()))
            })
        })
        .collect()
}

/// `name = value` defaults from a signature's parameter list.
fn param_defaults(desc: ElementRef) -> Vec<(String, String)> {
    let Some(list) = first_child(desc, "div", Some("tsd-parameters"))
        .and_then(|d| first_child(d, "ul", Some("tsd-parameter-list")))
    else {
        return vec![];
    };
    children(list, "li")
        .into_iter()
        .filter_map(|li| {
            let name = one(li, "span.tsd-kind-parameter").map(text_of)?;
            let text = text_of(li);
            let (_, default) = text.split_once(" = ")?;
            Some((name, default.trim().to_string()))
        })
        .collect()
}

/// The `tsd-kind-*` class of the signature's name, e.g. `tsd-kind-property`.
fn sig_kind(sig: ElementRef) -> Option<String> {
    all(sig, "span")
        .into_iter()
        .flat_map(|s| s.value().classes().map(str::to_string).collect::<Vec<_>>())
        .find(|c| {
            c.starts_with("tsd-kind-")
                && c != "tsd-kind-parameter"
                && c != "tsd-kind-type-parameter"
        })
}

/// Signature divs of a member section with the element that holds their description.
fn signature_slots(section: ElementRef) -> Vec<(ElementRef, ElementRef)> {
    match first_child(section, "ul", Some("tsd-signatures")) {
        Some(ul) => children(ul, "li")
            .into_iter()
            .filter_map(|li| first_child(li, "div", Some("tsd-signature")).map(|sig| (li, sig)))
            .collect(),
        None => first_child(section, "div", Some("tsd-signature"))
            .map(|sig| (section, sig))
            .into_iter()
            .collect(),
    }
}

fn read_entry(scope: ElementRef, sig_el: ElementRef) -> Entry {
    let desc = first_child(scope, "div", Some("tsd-description")).unwrap_or(scope);
    let text = text_of(sig_el);
    // The kind span is the primary signal; the printed keyword is the fallback.
    let by_keyword = match text.split_once(' ').map(|(k, _)| k) {
        Some("get") => Some(K_GET.to_string()),
        Some("set") => Some(K_SET.to_string()),
        Some("new") => Some(K_CTOR.to_string()),
        _ => None,
    };
    Entry {
        kind: sig_kind(sig_el).or(by_keyword),
        sig: parse_sig(&text),
        doc: read_doc(&comment_blocks(desc), &tag_texts(desc)),
        location: first_child(desc, "aside", Some("tsd-sources")).and_then(location_of),
        relations: relation_notes(desc),
        defaults: param_defaults(desc),
    }
}

fn visibility_of(section: ElementRef, tags: &[String]) -> Visibility {
    if has_class(&section, "tsd-is-private") || tags.iter().any(|t| t == "Private") {
        Visibility::Private
    } else if has_class(&section, "tsd-is-protected") || tags.iter().any(|t| t == "Protected") {
        Visibility::Protected
    } else {
        Visibility::Public
    }
}

fn tag_modifiers(tags: &[String]) -> Vec<String> {
    [
        ("Static", "static"),
        ("Abstract", "abstract"),
        ("Readonly", "readonly"),
        ("Optional", "optional"),
    ]
    .iter()
    .filter(|(tag, _)| tags.iter().any(|t| t == tag))
    .map(|(_, m)| m.to_string())
    .collect()
}

fn parent_of(p: &HtmlPage) -> Option<String> {
    (!p.owner.is_empty()).then(|| p.owner.join("."))
}

/// Lines of the interface header block, split at `<br>`.
fn signature_lines(e: ElementRef) -> Vec<String> {
    let mut lines = vec![String::new()];
    for child in e.children() {
        let piece = match (child.value().as_text(), ElementRef::wrap(child)) {
            (Some(t), _) => t.to_string(),
            (None, Some(c)) if c.value().name() == "br" => {
                lines.push(String::new());
                continue;
            }
            (None, Some(c)) => c.text().collect::<String>(),
            (None, None) => continue,
        };
        if let Some(line) = lines.last_mut() {
            line.push_str(&piece);
        }
    }
    lines.iter().map(|l| collapse(l)).collect()
}

// ----- symbols -----

impl HtmlCtx {
    fn unique(&mut self, id: String) -> String {
        if self.used.insert(id.clone()) {
            return id;
        }
        (2..)
            .map(|n| format!("{id}~{n}"))
            .find(|c| self.used.insert(c.clone()))
            .unwrap_or(id)
    }

    fn note(&mut self, symbol: &str, reason: &str) {
        self.unresolved.push(Unresolved {
            symbol: Some(symbol.to_string()),
            reason: reason.to_string(),
        });
    }

    /// An inherited/overridden label such as `Base.count` becomes `Base#count` when `Base` is in
    /// the dump.
    fn relation_label(&self, label: &str) -> String {
        match label.rsplit_once('.') {
            Some((owner, member)) if self.known.contains(owner) => format!("{owner}#{member}"),
            _ => label.to_string(),
        }
    }

    fn decorate(&self, s: &mut Symbol, e: &Entry) {
        apply_doc(s, &e.doc);
        s.location = e.location.clone();
        for (key, label) in &e.relations {
            s.ext
                .insert((*key).into(), json!(self.relation_label(label)));
        }
    }

    fn link_type(&self, li: ElementRef, text: String) -> TypeRef {
        let target = all(li, "a")
            .iter()
            .filter_map(|a| a.value().attr("href"))
            .filter_map(|h| {
                h.rsplit('/')
                    .next()?
                    .strip_suffix(".html")
                    .map(str::to_string)
            })
            .find(|id| self.known.contains(id));
        TypeRef {
            text,
            origin: if target.is_some() {
                Origin::Internal
            } else {
                Origin::Unknown
            },
            target,
            args: vec![],
            nullable: None,
        }
    }

    fn page(&mut self, p: &HtmlPage) {
        match p.kind {
            PageKind::Function => self.function_page(p),
            PageKind::Variable | PageKind::TypeAlias => self.value_page(p),
            PageKind::Class | PageKind::Interface => self.class_page(p),
            PageKind::Enum => self.enum_page(p),
            PageKind::Namespace | PageKind::Module => self.namespace_page(p),
        }
    }

    fn page_symbol(&self, p: &HtmlPage, kind: Kind) -> Symbol {
        let mut s = Symbol::new(p.id.clone(), kind, p.name.clone());
        s.visibility = Visibility::Public;
        s.parent = parent_of(p);
        let root = p.doc.root_element();
        apply_doc(&mut s, &read_doc(&page_comments(root), &p.labels));
        s.location = page_aside(root).and_then(location_of);
        s
    }

    fn namespace_page(&mut self, p: &HtmlPage) {
        let mut s = self.page_symbol(p, Kind::Other);
        let ts_kind = if p.kind == PageKind::Module {
            "module"
        } else {
            "namespace"
        };
        s.ext.insert("ts_kind".into(), json!(ts_kind));
        self.out.push(s);
    }

    fn function_page(&mut self, p: &HtmlPage) {
        let root = p.doc.root_element();
        for li in all(root, "div.col-content ul.tsd-signatures > li") {
            let Some(sig_el) = first_child(li, "div", Some("tsd-signature")) else {
                continue;
            };
            let entry = read_entry(li, sig_el);
            let slot = Slot {
                name: p.name.clone(),
                base: p.id.clone(),
                parent: parent_of(p),
                visibility: Visibility::Public,
                modifiers: vec![],
            };
            self.callable(Kind::Function, slot, &entry, &[]);
        }
    }

    fn value_page(&mut self, p: &HtmlPage) {
        let root = p.doc.root_element();
        let Some(sig_el) = all(root, "div.col-content > div.tsd-signature")
            .into_iter()
            .next()
        else {
            self.note(&p.id, "page has no declaration signature");
            return;
        };
        let parsed = parse_sig(&text_of(sig_el));
        let type_params = p.generics.as_deref().map(parse_tparams).unwrap_or_default();
        let scope: Vec<String> = type_params.iter().map(|t| t.name.clone()).collect();
        let kind = match p.kind {
            PageKind::Variable if p.is_const => Kind::Constant,
            PageKind::Variable => Kind::Variable,
            _ => Kind::TypeAlias,
        };
        let mut s = self.page_symbol(p, kind);
        s.type_params = type_params;
        s.ty = parsed.ty.as_deref().map(|t| type_ref(t, &scope));
        if kind != Kind::TypeAlias {
            s.value = parsed.value;
        }
        self.out.push(s);
    }

    fn class_page(&mut self, p: &HtmlPage) {
        let kind = if p.kind == PageKind::Interface {
            Kind::Interface
        } else {
            Kind::Class
        };
        let type_params = p.generics.as_deref().map(parse_tparams).unwrap_or_default();
        let scope: Vec<String> = type_params.iter().map(|t| t.name.clone()).collect();
        let mut s = self.page_symbol(p, kind);
        if p.is_abstract {
            s.modifiers.push("abstract".into());
        }
        s.type_params = type_params;
        s.supertypes = self.supertypes(p);
        self.out.push(s);
        self.members(p, &scope);
        if p.kind == PageKind::Interface {
            self.call_signatures(p, &scope);
        }
    }

    fn enum_page(&mut self, p: &HtmlPage) {
        let s = self.page_symbol(p, Kind::Enum);
        self.out.push(s);
        self.members(p, &[]);
    }

    fn supertypes(&self, p: &HtmlPage) -> Vec<Supertype> {
        let root = p.doc.root_element();
        let mut found: Vec<(&str, TypeRef)> = vec![];
        // The hierarchy: the item above this page's own item is its direct base.
        for target in all(root, "section.tsd-hierarchy span.tsd-hierarchy-target") {
            if text_of(target) != p.name {
                continue;
            }
            let base_item = target
                .parent()
                .and_then(|n| n.parent())
                .and_then(|n| n.parent())
                .and_then(ElementRef::wrap)
                .filter(|li| has_class(li, "tsd-hierarchy-item"));
            if let Some(li) = base_item {
                found.push(("extends", self.link_type(li, own_text(li, &["ul"]))));
            }
        }
        for panel in all(root, "section.tsd-panel") {
            let relation = match one(panel, "h4").map(text_of).as_deref() {
                Some("Extends") => "extends",
                Some("Implements") => "implements",
                _ => continue,
            };
            for li in all(panel, "ul.tsd-hierarchy > li") {
                found.push((relation, self.link_type(li, own_text(li, &["ul"]))));
            }
        }
        let mut out: Vec<Supertype> = vec![];
        for (relation, ty) in found {
            if !out
                .iter()
                .any(|s| s.relation == relation && s.ty.text == ty.text)
            {
                out.push(Supertype {
                    relation: relation.into(),
                    ty,
                });
            }
        }
        out
    }

    fn members(&mut self, p: &HtmlPage, scope: &[String]) {
        let root = p.doc.root_element();
        let instance = matches!(p.kind, PageKind::Class | PageKind::Interface);
        for section in all(root, "section.tsd-member") {
            self.member(p, section, instance, scope);
        }
        for li in all(root, "li.tsd-index-signature") {
            self.index_signature(p, li, scope);
        }
    }

    fn member(&mut self, p: &HtmlPage, section: ElementRef, instance: bool, scope: &[String]) {
        let Some(h3) = one(section, "h3") else {
            return;
        };
        let name = first_child(h3, "span", None)
            .map(text_of)
            .unwrap_or_default();
        if name.is_empty() {
            self.note(&p.id, "member without a name");
            return;
        }
        let tags = tag_texts(h3);
        let is_static = tags.iter().any(|t| t == "Static");
        let sep = if instance && !is_static { '#' } else { '.' };
        let base = format!("{}{sep}{name}", p.id);
        let visibility = visibility_of(section, &tags);
        let modifiers = tag_modifiers(&tags);
        let mut getset: Vec<Entry> = vec![];
        for (scope_el, sig_el) in signature_slots(section) {
            let entry = read_entry(scope_el, sig_el);
            let slot = Slot {
                name: name.clone(),
                base: base.clone(),
                parent: Some(p.id.clone()),
                visibility,
                modifiers: modifiers.clone(),
            };
            match entry.kind.as_deref() {
                Some(K_GET) | Some(K_SET) => getset.push(entry),
                Some(K_ENUM) => self.enum_member(p, &name, &entry),
                Some(K_CTOR) => self.callable(Kind::Constructor, slot, &entry, scope),
                Some(K_PROP) => self.property(slot, &entry, scope),
                _ if entry.sig.params.is_some() => self.callable(Kind::Method, slot, &entry, scope),
                _ => self.property(slot, &entry, scope),
            }
        }
        if !getset.is_empty() {
            let slot = Slot {
                name: name.clone(),
                base: base.clone(),
                parent: Some(p.id.clone()),
                visibility,
                modifiers,
            };
            self.accessor(slot, &getset, scope);
        }
    }

    fn enum_member(&mut self, p: &HtmlPage, name: &str, entry: &Entry) {
        let id = self.unique(format!("{}.{name}", p.id));
        let mut s = Symbol::new(id, Kind::EnumCase, name);
        s.visibility = Visibility::Public;
        s.parent = Some(p.id.clone());
        s.value = entry.sig.ty.clone();
        self.decorate(&mut s, entry);
        self.out.push(s);
    }

    fn property(&mut self, slot: Slot, entry: &Entry, scope: &[String]) {
        let mut modifiers = slot.modifiers.clone();
        if entry.sig.optional && !modifiers.iter().any(|m| m == "optional") {
            modifiers.push("optional".into());
        }
        let id = self.unique(slot.base.clone());
        let mut s = Symbol::new(id, Kind::Property, slot.name.clone());
        s.parent = slot.parent.clone();
        s.visibility = slot.visibility;
        s.modifiers = modifiers;
        s.ty = entry.sig.ty.as_deref().map(|t| type_ref(t, scope));
        s.value = entry.sig.value.clone();
        self.decorate(&mut s, entry);
        self.out.push(s);
    }

    fn accessor(&mut self, slot: Slot, entries: &[Entry], scope: &[String]) {
        let get = entries.iter().find(|e| e.kind.as_deref() == Some(K_GET));
        let set = entries.iter().find(|e| e.kind.as_deref() == Some(K_SET));
        let Some(src) = get.or(set) else {
            return;
        };
        let ty = get
            .and_then(|g| g.sig.ty.clone())
            .or_else(|| set.and_then(|s| s.sig.params.as_ref()?.first()?.ty.clone()));
        let mut modifiers = slot.modifiers.clone();
        if set.is_none() && !modifiers.iter().any(|m| m == "readonly") {
            modifiers.push("readonly".into());
        }
        let accessor = match (get.is_some(), set.is_some()) {
            (true, true) => "get/set",
            (true, false) => "get",
            _ => "set",
        };
        let id = self.unique(slot.base.clone());
        let mut s = Symbol::new(id, Kind::Property, slot.name.clone());
        s.parent = slot.parent.clone();
        s.visibility = slot.visibility;
        s.modifiers = modifiers;
        s.ty = ty.as_deref().map(|t| type_ref(t, scope));
        s.ext.insert("accessor".into(), json!(accessor));
        self.decorate(&mut s, src);
        self.out.push(s);
    }

    fn callable(&mut self, kind: Kind, slot: Slot, entry: &Entry, scope: &[String]) {
        let Some(params) = entry.sig.params.as_ref() else {
            return;
        };
        let key = params
            .iter()
            .map(|q| {
                let ty = q.ty.as_deref().unwrap_or("any").replace(' ', "");
                format!("{}{ty}", if q.rest { "..." } else { "" })
            })
            .collect::<Vec<_>>()
            .join(",");
        let id = self.unique(format!("{}({key})", slot.base));
        let type_params = entry
            .sig
            .tparams
            .as_deref()
            .map(parse_tparams)
            .unwrap_or_default();
        let mut scope: Vec<String> = scope.to_vec();
        scope.extend(type_params.iter().map(|t| t.name.clone()));
        let signature = Signature {
            params: params
                .iter()
                .map(|q| {
                    let default = entry
                        .defaults
                        .iter()
                        .find(|(n, _)| *n == q.name)
                        .map(|(_, d)| d.clone());
                    Param {
                        name: q.name.clone(),
                        kind: if q.rest {
                            ParamKind::Variadic
                        } else {
                            ParamKind::Positional
                        },
                        ty: q.ty.as_deref().map(|t| type_ref(t, &scope)),
                        optional: q.optional || default.is_some(),
                        default,
                    }
                })
                .collect(),
            returns: entry.sig.ty.as_deref().map(|t| type_ref(t, &scope)),
            throws: vec![],
        };
        let mut modifiers = slot.modifiers.clone();
        if entry.sig.optional && !modifiers.iter().any(|m| m == "optional") {
            modifiers.push("optional".into());
        }
        let mut s = Symbol::new(id, kind, slot.name.clone());
        s.parent = slot.parent.clone();
        s.visibility = slot.visibility;
        s.modifiers = modifiers;
        s.type_params = type_params;
        s.signature = Some(signature);
        self.decorate(&mut s, entry);
        self.out.push(s);
    }

    fn index_signature(&mut self, p: &HtmlPage, li: ElementRef, scope: &[String]) {
        let Some(sig_el) = first_child(li, "div", Some("tsd-signature")) else {
            return;
        };
        let sig = parse_sig(&text_of(sig_el));
        let Some(key) = sig.index_key.clone() else {
            self.note(&p.id, "index signature without a key");
            return;
        };
        let key_type = key
            .split_once(':')
            .map(|(_, t)| t.trim().replace(' ', ""))
            .unwrap_or_else(|| "any".into());
        let id = self.unique(format!("{}#[{key_type}]", p.id));
        let mut s = Symbol::new(id, Kind::Other, format!("[{key}]"));
        s.parent = Some(p.id.clone());
        s.ty = sig.ty.as_deref().map(|t| type_ref(t, scope));
        s.ext.insert("ts_kind".into(), json!("index_signature"));
        self.out.push(s);
    }

    /// Interface call signatures are not member sections; they are lines of the header block.
    fn call_signatures(&mut self, p: &HtmlPage, scope: &[String]) {
        let root = p.doc.root_element();
        let Some(header) = all(root, "div.col-content > div.tsd-signature")
            .into_iter()
            .next()
        else {
            return;
        };
        for line in signature_lines(header) {
            // A call signature is printed without a name: `(x: number): string;`.
            let line = line.trim().trim_end_matches(';').trim();
            if !(line.starts_with('(') || line.starts_with('<')) {
                continue;
            }
            let sig = parse_sig(&format!("call{line}"));
            if sig.params.is_none() {
                continue;
            }
            let entry = Entry {
                kind: Some(K_CALL.into()),
                sig,
                doc: HtmlDoc::default(),
                location: None,
                relations: vec![],
                defaults: vec![],
            };
            let slot = Slot {
                name: "()".into(),
                base: format!("{}#()", p.id),
                parent: Some(p.id.clone()),
                visibility: Visibility::Public,
                modifiers: vec![],
            };
            self.callable(Kind::Method, slot, &entry, scope);
            if let Some(last) = self.out.last_mut() {
                last.ext.insert("call_signature".into(), json!(true));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    const PROBE: &str = include_str!(
        "../../../languages/typescript/fixtures/samples/typedoc-probe-all-constructs.json"
    );
    const ESLINT: &str =
        include_str!("../../../languages/typescript/fixtures/samples/typedoc-eslint-defaults.json");

    fn sym<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("no symbol {id}"))
    }

    #[test]
    fn probe_counts_and_determinism() {
        let s = adapt(PROBE).unwrap();
        assert_eq!(s.symbols.len(), 76);
        assert!(s.unresolved.is_empty());
        assert_eq!(s.language, "typescript");
        assert_eq!(s.package, "@mridang/eslint-defaults");
        assert_eq!(s.source.format_version.as_deref(), Some("2.0"));
        let ids: Vec<_> = s.symbols.iter().map(|x| x.id.clone()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(ids, sorted);
        assert_eq!(s, adapt(PROBE).unwrap());
        assert!(ids.iter().all(|i| !i.contains("__type")));
        let count = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
        assert_eq!(count(Kind::Class), 6);
        assert_eq!(count(Kind::Interface), 5);
        assert_eq!(count(Kind::Enum), 4);
    }

    #[test]
    fn class_impl_is_fully_mapped() {
        let s = adapt(PROBE).unwrap();
        let c = sym(&s, "Impl");
        assert_eq!(c.kind, Kind::Class);
        assert_eq!(
            c.deprecated.as_ref().and_then(|d| d.message.as_deref()),
            Some("use B")
        );
        let rels: Vec<_> = c
            .supertypes
            .iter()
            .map(|t| (t.relation.as_str(), t.ty.text.as_str()))
            .collect();
        assert_eq!(
            rels,
            [
                ("extends", "Base<number>"),
                ("implements", "Iterable<number>")
            ]
        );
        assert_eq!(c.supertypes[0].ty.origin, Origin::Internal);
        assert_eq!(c.supertypes[0].ty.target.as_deref(), Some("Base"));
        assert_eq!(c.supertypes[1].ty.origin, Origin::Builtin);

        let ctor = sym(&s, "Impl#constructor(string,number,...string[])");
        assert_eq!(ctor.kind, Kind::Constructor);
        assert_eq!(ctor.parent.as_deref(), Some("Impl"));
        let sig = ctor.signature.as_ref().unwrap();
        let ps: Vec<_> = sig
            .params
            .iter()
            .map(|p| {
                (
                    p.name.as_str(),
                    p.ty.as_ref().unwrap().text.as_str(),
                    p.optional,
                    p.kind,
                )
            })
            .collect();
        assert_eq!(
            ps,
            [
                ("name", "string", false, ParamKind::Positional),
                ("opt", "number", true, ParamKind::Positional),
                ("rest", "string[]", false, ParamKind::Variadic),
            ]
        );
        assert_eq!(
            sig.returns.as_ref().unwrap().target.as_deref(),
            Some("Impl")
        );
    }

    #[test]
    fn visibility_modifiers_and_inheritance() {
        let s = adapt(PROBE).unwrap();
        assert_eq!(sym(&s, "Base#hidden").visibility, Visibility::Private);
        assert_eq!(sym(&s, "Base#secret").visibility, Visibility::Protected);
        assert_eq!(sym(&s, "Base#id").modifiers, ["readonly"]);
        assert_eq!(sym(&s, "Base#id").value.as_deref(), Some("'x'"));
        assert_eq!(sym(&s, "Base").modifiers, ["abstract"]);
        assert_eq!(sym(&s, "Base#run(T)").modifiers, ["abstract"]);
        assert_eq!(sym(&s, "Base.create()").modifiers, ["static"]);
        assert_eq!(sym(&s, "Base").docs.as_deref(), Some("A base."));
        assert_eq!(
            sym(&s, "Base").type_params[0]
                .default
                .as_ref()
                .unwrap()
                .text,
            "string"
        );
        assert_eq!(sym(&s, "Impl#secret").ext["inherited_from"], "Base#secret");
        assert_eq!(
            sym(&s, "Impl#constructor(string,number,...string[])").ext["overwrites"],
            "Base#constructor()"
        );
    }

    #[test]
    fn overloads_accessors_and_interface_signatures() {
        let s = adapt(PROBE).unwrap();
        assert_eq!(
            sym(&s, "ov(string)")
                .signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .text,
            "string"
        );
        assert_eq!(sym(&s, "ov(number)").kind, Kind::Function);
        assert!(
            s.symbols.iter().any(|x| x.id == "Impl#over(string)")
                && s.symbols.iter().any(|x| x.id == "Impl#over(number)")
        );
        let v = sym(&s, "Impl#v");
        assert_eq!(
            (v.kind, v.ext["accessor"].as_str()),
            (Kind::Property, Some("get/set"))
        );
        assert_eq!(v.ty.as_ref().unwrap().text, "number");
        assert_eq!(sym(&s, "Opts#()(number)").ext["call_signature"], true);
        assert_eq!(
            sym(&s, "Opts#constructor(string)").ext["construct_signature"],
            true
        );
        assert_eq!(
            sym(&s, "Opts#[string]").ty.as_ref().unwrap().text,
            "unknown"
        );
        assert_eq!(sym(&s, "Opts#a").modifiers, ["optional"]);
        assert_eq!(
            sym(&s, "Opts").supertypes[0].ty.text,
            "Record<string, unknown>"
        );
        assert_eq!(sym(&s, "Opts").supertypes[0].ty.origin, Origin::Builtin);
    }

    #[test]
    fn types_values_internal_and_reexports() {
        let s = adapt(PROBE).unwrap();
        let ty = |id: &str| sym(&s, id).ty.as_ref().unwrap().text.clone();
        assert_eq!(ty("U"), "\"a\" | \"b\" | number");
        assert_eq!(sym(&s, "U").ty.as_ref().unwrap().args.len(), 3);
        assert_eq!(ty("Cond"), "T extends string ? \"S\" : never");
        assert_eq!(ty("Mapped"), "{ readonly [K in keyof T]?: T[K] }");
        assert_eq!(ty("Tpl"), "`x-${string}`");
        assert_eq!(ty("inferred"), "{ a: number; b: number[] }");
        let f = sym(&s, "f(T,number,string)");
        assert_eq!(f.type_params[0].bounds[0].text, "object");
        assert_eq!(
            f.signature.as_ref().unwrap().returns.as_ref().unwrap().text,
            "asserts a is T"
        );
        assert_eq!(
            f.signature.as_ref().unwrap().params[1].default.as_deref(),
            Some("3")
        );
        assert_eq!(sym(&s, "E.B").value.as_deref(), Some("\"b\""));
        assert_eq!(sym(&s, "CE").modifiers, ["const"]);
        assert_eq!(sym(&s, "k").kind, Kind::Constant);
        assert_eq!(sym(&s, "inferred").kind, Kind::Variable);
        assert_eq!(sym(&s, "inferred").ext["value_elided"], true);
        assert!(sym(&s, "hidden()").internal);
        assert_eq!(sym(&s, "hidden()").annotations, ["@internal"]);
        let r = sym(&s, "Renamed");
        assert_eq!(
            (r.kind, r.ext["reexport_of"].as_str()),
            (Kind::Class, Some("Impl"))
        );
        assert!(r.deprecated.is_some());
        assert_eq!(sym(&s, "ns.Impl").ext["reexport_of"], "Impl");
        assert_eq!(sym(&s, "NS.z").parent.as_deref(), Some("NS"));
    }

    #[test]
    fn real_package_sample() {
        let s = adapt(ESLINT).unwrap();
        assert_eq!(s.symbols.len(), 1);
        let d = &s.symbols[0];
        assert_eq!((d.id.as_str(), d.kind), ("default", Kind::Constant));
        let t = d.ty.as_ref().unwrap();
        assert_eq!(
            (t.text.as_str(), t.origin),
            ("ESLint.Plugin", Origin::External)
        );
        assert_eq!(d.ext["value_elided"], true);
    }

    #[test]
    fn raw_typedoc_fields_are_kept_in_ext() {
        let s = adapt(PROBE).unwrap();
        let c = sym(&s, "Impl");
        assert_eq!(c.ext["variant"], "declaration");
        assert!(c.ext["kind"].is_number() && c.ext["sources"][0]["line"].is_number());
        assert!(s.symbols[0].ext["typedoc_root"]["schemaVersion"].is_string());
    }

    #[test]
    fn rejects_bad_input() {
        assert!(adapt("not json").is_err());
        assert!(adapt("[]").is_err());
        assert!(
            adapt("{}")
                .unwrap_err()
                .to_string()
                .contains("schemaVersion")
        );
        let e = adapt(r#"{"schemaVersion":"3.0","name":"x"}"#).unwrap_err();
        assert!(e.to_string().contains("unsupported"));
    }

    #[test]
    fn type_parameters_in_scope_are_type_param_origin() {
        let s = adapt(PROBE).unwrap();
        let p = sym(&s, "Base#run(T)");
        let t = p.signature.as_ref().unwrap().params[0].ty.as_ref().unwrap();
        assert_eq!(
            (t.text.as_str(), t.origin, t.target.as_deref()),
            ("T", Origin::TypeParam, None)
        );
        let f = sym(&s, "f(T,number,string)");
        let ft = f.signature.as_ref().unwrap().params[0].ty.as_ref().unwrap();
        assert_eq!(ft.origin, Origin::TypeParam);
        let k = sym(&s, "Opts#b").ty.as_ref().unwrap();
        assert_eq!((k.text.as_str(), k.origin), ("K", Origin::TypeParam));
    }

    #[test]
    fn own_package_types_missing_from_dump_are_internal_without_target() {
        let input = r#"{"schemaVersion":"2.0","packageName":"pkg","name":"pkg","children":[
            {"id":1,"name":"run","kind":64,"flags":{},"signatures":[{"id":2,"name":"run","kind":4096,"flags":{},
              "parameters":[
                {"id":3,"name":"req","kind":32768,"flags":{},"type":{"type":"reference","target":99,"name":"Request","package":"pkg"}},
                {"id":4,"name":"m","kind":32768,"flags":{},"type":{"type":"reference","name":"Missing","target":{"packageName":"","packagePath":"src/missing.ts","qualifiedName":"Missing"}}}],
              "type":{"type":"reference","name":"Gone","target":{"packageName":"pkg","packagePath":"src/gone.ts","qualifiedName":"Gone"}}}]}]}"#;
        let s = adapt(input).unwrap();
        let sig = s
            .symbols
            .iter()
            .find(|x| x.name == "run")
            .unwrap()
            .signature
            .clone()
            .unwrap();
        for t in [&sig.params[0].ty, &sig.params[1].ty] {
            let t = t.as_ref().unwrap();
            assert_eq!(
                (t.origin, t.target.as_deref()),
                (Origin::Internal, None),
                "{}",
                t.text
            );
        }
        let r = sig.returns.unwrap();
        assert_eq!((r.origin, r.target.as_deref()), (Origin::Internal, None));
    }

    #[test]
    fn builtin_and_foreign_types_are_not_internal() {
        let input = r#"{"schemaVersion":"2.0","packageName":"pkg","name":"pkg","children":[
            {"id":1,"name":"run","kind":64,"flags":{},"signatures":[{"id":2,"name":"run","kind":4096,"flags":{},
              "parameters":[
                {"id":3,"name":"p","kind":32768,"flags":{},"type":{"type":"reference","name":"Promise","target":-1,"package":"typescript"}},
                {"id":4,"name":"f","kind":32768,"flags":{},"type":{"type":"reference","name":"Foo","target":{"packageName":"left-pad","packagePath":"index.d.ts","qualifiedName":"Foo"}}}],
              "type":{"type":"intrinsic","name":"string"}}]}]}"#;
        let s = adapt(input).unwrap();
        let sig = s
            .symbols
            .iter()
            .find(|x| x.name == "run")
            .unwrap()
            .signature
            .clone()
            .unwrap();
        assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
        let foreign = sig.params[1].ty.as_ref().unwrap();
        assert_eq!(
            (foreign.origin, foreign.target.as_deref()),
            (Origin::External, None)
        );
        assert_eq!(sig.returns.unwrap().origin, Origin::Builtin);
    }

    #[test]
    fn unknown_type_nodes_are_reported() {
        let input = r#"{"schemaVersion":"2.0","name":"p","children":[
            {"id":1,"name":"T","kind":2097152,"flags":{},"type":{"type":"weird"}}]}"#;
        let s = adapt(input).unwrap();
        assert_eq!(s.symbols.len(), 1);
        assert_eq!(s.unresolved.len(), 1);
        assert_eq!(s.unresolved[0].symbol.as_deref(), Some("T"));
    }

    const LEAK_DEMO: &str =
        include_str!("../../../languages/typescript/fixtures/samples/leakdemo.json");

    fn leak_demo_return<'a>(s: &'a Snapshot, id: &str) -> &'a TypeRef {
        sym(s, id)
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .expect("return type")
    }

    #[test]
    fn leak_demo_internal_type_is_flagged_and_leaks_through_peek() {
        let s = adapt(LEAK_DEMO).unwrap();
        assert_eq!(s.package, "demo-lib");
        assert_eq!(sym(&s, "Internals").kind, Kind::Class);
        assert!(sym(&s, "Internals").internal);
        assert_eq!(sym(&s, "Internals").annotations, ["@internal"]);
        assert!(!sym(&s, "Client").internal);
        assert_eq!(sym(&s, "Client#peek()").visibility, Visibility::Public);
        let ret = leak_demo_return(&s, "Client#peek()");
        assert_eq!(ret.text, "Internals");
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target.as_deref(), Some("Internals"));
    }

    #[test]
    fn leak_demo_dependency_type_is_external() {
        let s = adapt(LEAK_DEMO).unwrap();
        let ret = leak_demo_return(&s, "Client#headers()");
        assert_eq!(ret.text, "Headers");
        assert_eq!(ret.origin, Origin::External);
        assert_eq!(ret.target, None);
        assert!(s.symbols.iter().all(|x| x.id != "Headers"));
    }

    #[test]
    fn leak_demo_unexported_type_is_internal_without_symbol() {
        let s = adapt(LEAK_DEMO).unwrap();
        let ret = leak_demo_return(&s, "Client#hidden()");
        assert_eq!(ret.text, "Hidden");
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target, None);
        assert!(s.symbols.iter().all(|x| x.id != "Hidden"));
    }

    #[test]
    fn leak_demo_transport_interface_is_exposed_by_constructor() {
        let s = adapt(LEAK_DEMO).unwrap();
        assert_eq!(sym(&s, "Transport").kind, Kind::Interface);
        assert_eq!(sym(&s, "Transport").visibility, Visibility::Public);
        let ctor = sym(&s, "Client#constructor(Transport)");
        let ty = ctor.signature.as_ref().unwrap().params[0]
            .ty
            .as_ref()
            .unwrap();
        assert_eq!(ty.text, "Transport");
        assert_eq!(
            (ty.origin, ty.target.as_deref()),
            (Origin::Internal, Some("Transport"))
        );
    }

    #[test]
    fn location_is_repo_relative_from_first_source() {
        let input = r#"{"schemaVersion":"2.0","name":"p","packageName":"p","kind":1,
          "symbolIdMap":{"0":{"packageName":"p","packagePath":"src/index.ts","qualifiedName":""}},
          "children":[{"id":9,"name":"publish","kind":64,"variant":"declaration","flags":{},
            "sources":[{"fileName":"index.ts","line":204,"character":22}],
            "signatures":[{"id":10,"name":"publish","kind":4096,"variant":"signature","flags":{},
              "type":{"type":"intrinsic","name":"void"}}]}]}"#;
        let s = adapt(input).unwrap();
        let l = s.symbols[0].location.as_ref().unwrap();
        assert_eq!((l.file.as_str(), l.line), ("src/index.ts", 204));
    }

    #[test]
    fn location_filled_for_probe_symbols() {
        let s = adapt(PROBE).unwrap();
        assert!(s.symbols.iter().filter(|x| x.location.is_some()).count() > 0);
        assert!(s.symbols.iter().all(|x| {
            x.location
                .as_ref()
                .is_none_or(|l| !l.file.starts_with('/') && l.line > 0)
        }));
    }

    /// One `typedoc --html` declaration page: breadcrumb (`owner` above `name`), title, body.
    fn html_page(owner: &[&str], name: &str, title: &str, body: &str) -> String {
        let mut crumbs: String = owner
            .iter()
            .map(|o| format!(r#"<li><a href="">{o}</a></li>"#))
            .collect();
        crumbs += &format!(r#"<li><a href="" aria-current="page">{name}</a></li>"#);
        format!(
            r#"<!DOCTYPE html><html><body><div class="col-content"><div class="tsd-page-title"><ul class="tsd-breadcrumb" aria-label="Breadcrumb">{crumbs}</ul><h1>{title}</h1></div>{body}</div></body></html>"#
        )
    }

    fn html_snapshot(pages: &[String]) -> Snapshot {
        let refs: Vec<&str> = pages.iter().map(String::as_str).collect();
        adapt_html(&refs).unwrap()
    }

    #[test]
    fn html_signature_text_gives_names_optionality_rest_and_types() {
        let s = parse_sig("greet(name: string, opts?: { loud?: boolean }): string");
        let ps = s.params.as_ref().unwrap();
        assert_eq!(ps.len(), 2);
        assert!(!ps[0].optional && ps[0].ty.as_deref() == Some("string"));
        assert!(ps[1].optional && ps[1].ty.as_deref() == Some("{ loud?: boolean }"));
        assert_eq!(s.ty.as_deref(), Some("string"));

        let s = parse_sig("old(a?: number, ...rest: string[]): void");
        let ps = s.params.unwrap();
        assert!(ps[0].optional && !ps[0].rest);
        assert!(ps[1].rest && ps[1].ty.as_deref() == Some("string[]"));

        let s = parse_sig("handler(req: Request, cb?: () => void): void");
        let ps = s.params.unwrap();
        assert_eq!(ps.len(), 2);
        assert_eq!(ps[1].ty.as_deref(), Some("() => void"));
        assert_eq!(s.ty.as_deref(), Some("void"));

        let s = parse_sig("count: number = 0");
        assert_eq!(
            (s.ty.as_deref(), s.value.as_deref()),
            (Some("number"), Some("0"))
        );
        assert!(s.params.is_none());
        assert!(parse_sig("host?: string").optional);

        let s = parse_sig("[key: string]: unknown");
        assert_eq!(s.index_key.as_deref(), Some("key: string"));
        assert_eq!(s.ty.as_deref(), Some("unknown"));

        assert_eq!(
            parse_sig("get name(): string").ty.as_deref(),
            Some("string")
        );
        let setter = parse_sig("set name(v: string)");
        assert_eq!(setter.params.unwrap().len(), 1);
        assert!(setter.ty.is_none());

        let s = parse_sig("identity<T extends object>(value: T): T");
        assert_eq!(s.tparams.as_deref(), Some("<T extends object>"));
        let s = parse_sig("new Base<T>(value: T): Base<T>");
        assert_eq!(s.ty.as_deref(), Some("Base<T>"));
    }

    #[test]
    fn html_type_parameters_keep_bounds_and_defaults() {
        let tp = parse_tparams("<T extends object = {}, U>");
        assert_eq!(tp.len(), 2);
        assert_eq!(tp[0].name, "T");
        assert_eq!(tp[0].bounds[0].text, "object");
        assert_eq!(tp[0].default.as_ref().unwrap().text, "{}");
        assert_eq!(tp[1].name, "U");
        assert!(tp[1].bounds.is_empty() && tp[1].default.is_none());
    }

    #[test]
    fn html_class_members_keep_modifiers_visibility_docs_and_location() {
        let body = r##"
<section class="tsd-panel tsd-comment"><div class="tsd-comment tsd-typography"><p>A store.</p></div></section>
<section class="tsd-panel tsd-member"><h3 id="value"><code class="tsd-tag">Readonly</code><span>value</span></h3>
<div class="tsd-signature"><span class="tsd-kind-property">value</span><span class="tsd-signature-symbol">:</span> <span class="tsd-signature-type">T</span></div>
<div class="tsd-comment tsd-typography"><p>the value</p></div>
<aside class="tsd-sources"><ul><li>Defined in index.ts:7</li></ul></aside></section>
<section class="tsd-panel tsd-member tsd-is-protected"><h3 id="get"><code class="tsd-tag">Protected</code><span>get</span></h3>
<ul class="tsd-signatures"><li><div class="tsd-signature">get(key: string): T | undefined</div>
<div class="tsd-description"><div class="tsd-comment tsd-typography"><p>Gets it.</p></div>
<h4 class="tsd-returns-title">Returns T | undefined</h4>
<div class="tsd-comment"><div class="tsd-tag-deprecated"><h4>Deprecated</h4><p>use fetch</p></div></div>
<aside class="tsd-sources"><ul><li>Defined in index.ts:9</li></ul></aside></div></li></ul></section>
"##;
        let title = r#"Class Store&lt;T&gt;<code class="tsd-tag">Abstract</code>"#;
        let page = html_page(&[], "Store", title, body);
        let s = html_snapshot(&[page]);

        let class = sym(&s, "Store");
        assert_eq!(class.kind, Kind::Class);
        assert_eq!(class.modifiers, vec!["abstract"]);
        assert_eq!(class.type_params[0].name, "T");
        assert_eq!(class.docs.as_deref(), Some("A store."));
        assert_eq!(class.visibility, Visibility::Public);

        let value = sym(&s, "Store#value");
        assert_eq!(value.kind, Kind::Property);
        assert_eq!(value.modifiers, vec!["readonly"]);
        let ty = value.ty.as_ref().unwrap();
        assert_eq!((ty.text.as_str(), ty.origin), ("T", Origin::TypeParam));
        assert_eq!(value.docs.as_deref(), Some("the value"));
        let l = value.location.as_ref().unwrap();
        assert_eq!((l.file.as_str(), l.line), ("index.ts", 7));

        let get = sym(&s, "Store#get(string)");
        assert_eq!(get.kind, Kind::Method);
        assert_eq!(get.visibility, Visibility::Protected);
        assert_eq!(get.docs.as_deref(), Some("Gets it."));
        assert_eq!(
            get.deprecated.as_ref().unwrap().message.as_deref(),
            Some("use fetch")
        );
        assert_eq!(
            get.signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .text,
            "T | undefined"
        );
    }

    #[test]
    fn html_hierarchy_and_implements_give_supertypes_and_inherited_members() {
        let animal = html_page(
            &[],
            "Animal",
            "Class Animal",
            r##"<section class="tsd-panel"><h4>Implements</h4><ul class="tsd-hierarchy"><li><a href="../interfaces/Shape.html">Shape</a></li></ul></section>"##,
        );
        let shape = html_page(&[], "Shape", "Interface Shape", "");
        let dog = html_page(
            &[],
            "Dog",
            "Class Dog",
            r##"<section class="tsd-panel tsd-hierarchy"><h4>Hierarchy</h4><ul class="tsd-hierarchy">
<li class="tsd-hierarchy-item"><a href="Animal.html">Animal</a><ul class="tsd-hierarchy">
<li class="tsd-hierarchy-item"><span class="tsd-hierarchy-target">Dog</span></li></ul></li></ul></section>
<section class="tsd-panel tsd-member tsd-is-inherited"><h3 id="count"><span>count</span></h3>
<div class="tsd-signature"><span class="tsd-kind-property">count</span>: <span class="tsd-signature-type">number</span></div>
<aside class="tsd-sources"><p>Inherited from <a href="Animal.html">Animal</a>.<a href="Animal.html#count">count</a></p></aside></section>"##,
        );
        let s = html_snapshot(&[animal, shape, dog]);

        let dog = sym(&s, "Dog");
        assert_eq!(dog.supertypes.len(), 1);
        assert_eq!(dog.supertypes[0].relation, "extends");
        assert_eq!(dog.supertypes[0].ty.text, "Animal");
        assert_eq!(dog.supertypes[0].ty.target.as_deref(), Some("Animal"));
        let animal = sym(&s, "Animal");
        assert_eq!(
            (
                animal.supertypes[0].relation.as_str(),
                animal.supertypes[0].ty.text.as_str()
            ),
            ("implements", "Shape")
        );
        assert_eq!(sym(&s, "Dog#count").ext["inherited_from"], "Animal#count");
    }

    #[test]
    fn html_overloads_and_accessors_follow_the_json_ids() {
        let f = html_page(
            &[],
            "f",
            "Function f",
            r##"<section class="tsd-panel"><ul class="tsd-signatures">
<li><div class="tsd-signature">f(a: string): void</div><div class="tsd-description"></div></li>
<li><div class="tsd-signature">f(a: number): void</div><div class="tsd-description"></div></li></ul></section>"##,
        );
        let box_page = html_page(
            &[],
            "Box",
            "Class Box",
            r##"<section class="tsd-panel tsd-member"><h3 id="size"><span>size</span></h3>
<ul class="tsd-signatures"><li><div class="tsd-signature">get size(): number</div></li>
<li><div class="tsd-signature">set size(v: number)</div></li></ul></section>
<section class="tsd-panel tsd-member"><h3 id="id"><span>id</span></h3>
<ul class="tsd-signatures"><li><div class="tsd-signature">get id(): string</div></li></ul></section>"##,
        );
        let s = html_snapshot(&[f, box_page]);
        assert_eq!(sym(&s, "f(string)").kind, Kind::Function);
        assert_eq!(sym(&s, "f(number)").kind, Kind::Function);
        let size = sym(&s, "Box#size");
        assert_eq!(size.ext["accessor"], "get/set");
        assert!(!size.modifiers.iter().any(|m| m == "readonly"));
        let id = sym(&s, "Box#id");
        assert_eq!(id.ext["accessor"], "get");
        assert_eq!(id.modifiers, vec!["readonly"]);
    }

    #[test]
    fn html_namespace_members_use_their_namespace_as_owner() {
        let ns = html_page(&[], "Util", "Namespace Util", "");
        let helper = html_page(
            &["Util"],
            "helper",
            "Function helper",
            r##"<section class="tsd-panel"><ul class="tsd-signatures"><li><div class="tsd-signature">helper(x: number): number</div></li></ul></section>"##,
        );
        let s = html_snapshot(&[ns, helper]);
        let util = sym(&s, "Util");
        assert_eq!(util.kind, Kind::Other);
        assert_eq!(util.ext["ts_kind"], "namespace");
        let h = sym(&s, "Util.helper(number)");
        assert_eq!(h.parent.as_deref(), Some("Util"));
        assert_eq!(
            h.signature.as_ref().unwrap().returns.as_ref().unwrap().text,
            "number"
        );
    }

    #[test]
    fn html_enum_members_and_const_variables() {
        let num = html_page(
            &[],
            "Num",
            "Enumeration Num",
            r##"<section class="tsd-panel tsd-member"><h3 id="a"><span>A</span></h3>
<div class="tsd-signature"><span class="tsd-kind-enum-member">A</span>: <span class="tsd-signature-type">1</span></div></section>"##,
        );
        let limit = html_page(
            &[],
            "LIMIT",
            r#"Variable LIMIT<code class="tsd-tag">Const</code>"#,
            r##"<div class="tsd-signature"><span class="tsd-kind-variable">LIMIT</span>: <span class="tsd-signature-type">number</span> = 10</div>"##,
        );
        let s = html_snapshot(&[num, limit]);
        let a = sym(&s, "Num.A");
        assert_eq!(a.kind, Kind::EnumCase);
        assert_eq!(a.value.as_deref(), Some("1"));
        let l = sym(&s, "LIMIT");
        assert_eq!((l.kind, l.value.as_deref()), (Kind::Constant, Some("10")));
        assert_eq!(l.ty.as_ref().unwrap().text, "number");
    }

    #[test]
    fn html_interface_call_and_index_signatures_are_kept() {
        let config = html_page(
            &[],
            "Config",
            "Interface Config",
            r##"<div class="tsd-signature"><span>interface</span> <span>Config</span> {<br/>
    port: number;<br/>    (x: number): string;<br/>}</div>
<section class="tsd-panel"><ul class="tsd-signatures"><li class="tsd-index-signature"><div class="tsd-signature">[key: string]: unknown</div></li></ul></section>
<section class="tsd-panel tsd-member"><h3 id="port"><code class="tsd-tag">Readonly</code><span>port</span></h3>
<div class="tsd-signature"><span class="tsd-kind-property">port</span>: <span class="tsd-signature-type">number</span></div></section>"##,
        );
        let s = html_snapshot(&[config]);
        let call = sym(&s, "Config#()(number)");
        assert_eq!(call.name, "()");
        assert_eq!(
            call.signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .text,
            "string"
        );
        assert_eq!(call.ext["call_signature"], true);
        let index = sym(&s, "Config#[string]");
        assert_eq!(index.ext["ts_kind"], "index_signature");
        assert_eq!(index.ty.as_ref().unwrap().text, "unknown");
        assert_eq!(sym(&s, "Config#port").modifiers, vec!["readonly"]);
    }

    #[test]
    fn html_internal_tag_and_function_location() {
        let page = html_page(
            &[],
            "hidden",
            "Function hidden",
            r##"<section class="tsd-panel"><ul class="tsd-signatures"><li>
<div class="tsd-signature">hidden(): void</div>
<div class="tsd-description"><code class="tsd-tag">Internal</code>
<aside class="tsd-sources"><ul><li>Defined in src/lib/hidden.ts:12</li></ul></aside></div></li></ul></section>"##,
        );
        let class = html_page(
            &[],
            "Hidden",
            r#"Class Hidden<code class="tsd-tag">Internal</code>"#,
            "",
        );
        let s = html_snapshot(&[page, class]);
        let h = sym(&s, "hidden()");
        assert!(h.internal);
        assert_eq!(h.annotations, vec!["@internal"]);
        let l = h.location.as_ref().unwrap();
        assert_eq!((l.file.as_str(), l.line), ("src/lib/hidden.ts", 12));
        let class = sym(&s, "Hidden");
        assert!(class.internal && class.annotations == ["@internal"]);
    }

    #[test]
    fn html_input_is_routed_for_typescript_and_needs_declaration_pages() {
        use crate::adapters::{InputFormat, adapt_with};
        let page = html_page(&[], "Shape", "Interface Shape", "");
        assert_eq!(InputFormat::detect(None, &page), InputFormat::Html);
        let s = adapt_with("typescript", InputFormat::Html, &[page.as_str()]).unwrap();
        assert_eq!(s.language, "typescript");
        assert_eq!(s.source.tool, "typedoc");
        let e = adapt_html(&["<html><body>nothing</body></html>"]).unwrap_err();
        assert!(e.to_string().contains("typedoc --html"), "{e}");
    }
}
