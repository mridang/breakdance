//! TypeDoc JSON (`typedoc --json`, `schemaVersion` 2.x) to the shared [`Snapshot`].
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

#[cfg(test)]
mod tests {
    use super::*;

    const PROBE: &str = include_str!("../../samples/typescript/typedoc-probe-all-constructs.json");
    const ESLINT: &str = include_str!("../../samples/typescript/typedoc-eslint-defaults.json");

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

    const LEAK_DEMO: &str = include_str!("../../samples/typescript/leakdemo.json");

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
}
