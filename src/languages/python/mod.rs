//! Python adapter: converts a Griffe JSON dump (`griffe dump`) into a [`Snapshot`]. The HTML
//! input ([`adapt_html`]) is the page mkdocstrings-python renders for each module, read into the
//! same dump shape and then handled by the same code.
//!
//! HTML input: what the page gives and what it does not.
//! - Read: module, class, function, method, property and attribute objects, their dotted paths
//!   (heading ids), signatures (names, kinds from the `/` and `*` markers, annotations, defaults,
//!   return types), class bases (the names as written, aliases already resolved by the renderer),
//!   labels (`classmethod`, `staticmethod`, `property`, `class-attribute`, ...), and the docstring
//!   as rendered text. A `self` or `cls` placeholder is put back in front of methods, because the
//!   renderer drops it; the adapter then drops it as it does for the dump.
//! - Not in the page (recorded per symbol in `ext.htmlMissing`): decorators (only the labels the
//!   renderer derives from them), `__all__`/exports, metaclass keywords, source locations, the raw
//!   docstring (rendered text instead), type arguments (annotations stay text), import origins
//!   (names resolve only against builtins and the pages), and re-exported aliases the renderer
//!   does not print. Inherited members are not printed on subclass pages; the adapter materialises
//!   them from the bases, as it does for the dump.
//!
//! Decisions (Griffe does not serialise `is_public`, aliases are not resolved, inherited members
//! are not materialised, deprecation is only a raw decorator):
//! - Ids are dotted Griffe paths (`pkg.mod.Class.method`), built from names only.
//! - Modules map to `Kind::Package`. Submodules are public unless their name is underscore-private;
//!   other members of a module with `__all__` (`exports`) are public iff listed there; without
//!   `__all__` they are public iff not underscore-private (dunders count as public). Imported names
//!   (aliases) not listed in `__all__` are private: `from m import x` and `from m import x as x`
//!   look identical in the dump, so the PEP 484 explicit re-export form cannot be honoured.
//!   A member of a private container is private.
//! - Aliases are chained to their final target inside the dump. An alias is emitted as a symbol
//!   at the alias path with the target's kind and `ext.alias_of`; the target's members are not
//!   copied (they live under the canonical path). Targets outside the dump get `Kind::Other`.
//! - Inherited members are materialised by walking `bases` that resolve inside the dump (DFS in
//!   declaration order, public functions and attributes only) with `ext.inherited_from`.
//! - `@deprecated(...)` (warnings/typing_extensions/`deprecated` package) and the Sphinx
//!   `.. deprecated::` docstring directive populate `deprecated`.
//! - The `self`/`cls` parameter of non-static methods is dropped (it is not part of the call).
//! - Annotation expression trees are printed to text; `args` are filled for subscripts and `|`
//!   unions. `origin` is derived from imports: stdlib/builtins are `Builtin`, names under the
//!   analysed package's root are `Internal` (with `target` only when the dump holds them),
//!   other roots `External`, unresolvable names `Unknown`. A type variable in scope (PEP 695
//!   `type_parameters` of the symbol or an enclosing one, or a module-level `TypeVar`,
//!   `ParamSpec` or `TypeVarTuple` assignment) is `TypeParam` with no `target`.
//! - Overload stubs are collapsed by Griffe: a function decorated `@overload` is reported as
//!   unresolved. Dynamic members are invisible to static analysis.

use crate::model::*;
use anyhow::{Result, anyhow, bail};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const BUILTINS: &[&str] = &[
    "None",
    "str",
    "int",
    "float",
    "bool",
    "bytes",
    "bytearray",
    "complex",
    "list",
    "dict",
    "set",
    "frozenset",
    "tuple",
    "object",
    "type",
    "range",
    "slice",
    "memoryview",
    "Exception",
    "BaseException",
    "NotImplemented",
    "Ellipsis",
    "callable",
    "property",
    "super",
    "any",
];

const STDLIB: &[&str] = &[
    "builtins",
    "typing",
    "typing_extensions",
    "collections",
    "abc",
    "enum",
    "dataclasses",
    "datetime",
    "decimal",
    "pathlib",
    "re",
    "os",
    "sys",
    "json",
    "functools",
    "types",
    "uuid",
    "contextlib",
    "io",
    "itertools",
    "logging",
    "warnings",
    "asyncio",
    "inspect",
    "numbers",
    "fractions",
    "string",
    "time",
    "threading",
    "urllib",
    "http",
    "email",
    "base64",
    "hashlib",
    "copy",
    "operator",
    "secrets",
    "socket",
    "ssl",
    "tempfile",
    "weakref",
    "queue",
    "array",
    "ipaddress",
    "zoneinfo",
    "concurrent",
    "collections.abc",
    "__future__",
];

/// Convert the raw python tool output into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let root: Value =
        serde_json::from_str(input).map_err(|e| anyhow!("invalid griffe JSON: {e}"))?;
    adapt_value(&root, "griffe")
}

/// Convert the mkdocstrings-python HTML pages (one per module) into a [`Snapshot`]. Pages that
/// hold no module object (the site index, 404, search) are skipped.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let dump = html::dump(pages)?;
    let mut snap = adapt_value(&dump, "mkdocstrings-python (html)")?;
    for s in &mut snap.symbols {
        s.ext
            .insert("htmlMissing".into(), Value::from(HTML_MISSING.to_vec()));
    }
    Ok(snap)
}

/// What the rendered pages do not carry, recorded on every symbol read from HTML.
const HTML_MISSING: &[&str] = &[
    "decorators",
    "exports",
    "metaclass",
    "source",
    "raw_docstring",
    "type_arguments",
    "import_origin",
    "reexports",
];

fn adapt_value(root: &Value, tool: &str) -> Result<Snapshot> {
    let obj = root
        .as_object()
        .ok_or_else(|| anyhow!("griffe dump must be a JSON object"))?;
    let mut packages: Vec<(&str, &Value)> = Vec::new();
    if obj.get("kind").and_then(Value::as_str).is_some() {
        let name = obj.get("name").and_then(Value::as_str).unwrap_or("");
        packages.push((name, root));
    } else {
        for (k, v) in obj {
            if v.get("kind").and_then(Value::as_str) != Some("module") {
                bail!("top-level entry `{k}` is not a griffe module object");
            }
            packages.push((k.as_str(), v));
        }
    }
    if packages.is_empty() {
        bail!("griffe dump contains no packages");
    }

    let mut cx = Ctx {
        roots: packages.iter().map(|(n, _)| n.to_string()).collect(),
        index: BTreeMap::new(),
        out: Vec::new(),
        unresolved: Vec::new(),
        unsupported: BTreeSet::new(),
        tparams: Vec::new(),
    };
    for (name, node) in &packages {
        cx.index_node(name, node);
    }
    for (name, node) in &packages {
        cx.emit_module(name, node, None, true);
    }
    for u in std::mem::take(&mut cx.unsupported) {
        cx.unresolved.push(Unresolved {
            symbol: None,
            reason: format!("unsupported griffe expression kind {u}; printed as placeholder"),
        });
    }
    let mut symbols = cx.out;
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    symbols.dedup_by(|a, b| a.id == b.id);
    let mut unresolved = cx.unresolved;
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    unresolved.dedup();
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "python".into(),
        package: packages
            .iter()
            .map(|(n, _)| *n)
            .collect::<Vec<_>>()
            .join(","),
        source: SourceInfo {
            tool: tool.into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved,
    })
}

struct Ctx<'a> {
    roots: Vec<String>,
    index: BTreeMap<String, &'a Value>,
    out: Vec<Symbol>,
    unresolved: Vec<Unresolved>,
    unsupported: BTreeSet<String>,
    /// Type parameter names of the symbols being emitted, innermost last.
    tparams: Vec<Vec<String>>,
}

fn tparam_names(node: &Value) -> Vec<String> {
    node.get("type_parameters")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|p| p.get("name").and_then(Value::as_str).map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// Name of the callee in `TypeVar("T")` or `typing.TypeVar("T")`.
fn callee_name(call: &Value) -> Option<&str> {
    let f = call.get("function")?;
    match f.get("cls").and_then(Value::as_str) {
        Some("ExprName") => f.get("name").and_then(Value::as_str),
        Some("ExprAttribute") => f
            .get("values")?
            .as_array()?
            .last()?
            .get("name")
            .and_then(Value::as_str),
        _ => None,
    }
}

fn is_typevar_decl(node: &Value) -> bool {
    kind_of(node) == "attribute"
        && node.get("value").is_some_and(|v| {
            v.get("cls").and_then(Value::as_str) == Some("ExprCall")
                && matches!(
                    callee_name(v),
                    Some("TypeVar" | "ParamSpec" | "TypeVarTuple")
                )
        })
}

fn kind_of(v: &Value) -> &str {
    v.get("kind").and_then(Value::as_str).unwrap_or("")
}

fn members(v: &Value) -> Option<&serde_json::Map<String, Value>> {
    v.get("members").and_then(Value::as_object)
}

fn is_dunder(name: &str) -> bool {
    name.len() > 4 && name.starts_with("__") && name.ends_with("__")
}

fn underscore_private(name: &str) -> bool {
    name.starts_with('_') && !is_dunder(name)
}

fn last_seg(s: &str) -> &str {
    s.rsplit('.').next().unwrap_or(s)
}

fn unquote(s: &str) -> String {
    let t = s
        .trim()
        .trim_start_matches(['r', 'b', 'f', 'R', 'B', 'F', 'u', 'U']);
    for q in ["\"\"\"", "'''", "\"", "'"] {
        if t.len() >= 2 * q.len() && t.starts_with(q) && t.ends_with(q) {
            return t[q.len()..t.len() - q.len()]
                .replace("\\n", "\n")
                .replace("\\'", "'")
                .replace("\\\"", "\"");
        }
    }
    s.trim().to_string()
}

fn is_quoted(s: &str) -> bool {
    let t = s.trim();
    t.len() >= 2
        && (t.starts_with('\'') || t.starts_with('"'))
        && t.ends_with(t.chars().next().unwrap())
}

impl<'a> Ctx<'a> {
    fn index_node(&mut self, path: &str, node: &'a Value) {
        self.index.insert(path.to_string(), node);
        if let Some(m) = members(node) {
            for (n, c) in m {
                self.index_node(&format!("{path}.{n}"), c);
            }
        }
    }

    // ---------------------------------------------------------------- resolution

    /// Follow alias nodes (also through aliased prefixes) to the canonical path.
    fn resolve_path(&self, path: &str) -> String {
        let mut cur = path.to_string();
        for _ in 0..32 {
            if let Some(n) = self.index.get(&cur) {
                if kind_of(n) == "alias"
                    && let Some(t) = n.get("target_path").and_then(Value::as_str)
                {
                    cur = t.to_string();
                    continue;
                }
                return cur;
            }
            let segs: Vec<&str> = cur.split('.').collect();
            let mut moved = false;
            for i in (1..segs.len()).rev() {
                let prefix = segs[..i].join(".");
                if let Some(n) = self.index.get(&prefix) {
                    if kind_of(n) == "alias"
                        && let Some(t) = n.get("target_path").and_then(Value::as_str)
                    {
                        cur = format!("{t}.{}", segs[i..].join("."));
                        moved = true;
                    }
                    break;
                }
            }
            if !moved {
                return cur;
            }
        }
        cur
    }

    fn module_of(&self, path: &str) -> String {
        let mut p = path.to_string();
        loop {
            if self.index.get(&p).is_some_and(|n| kind_of(n) == "module") {
                return p;
            }
            match p.rfind('.') {
                Some(i) => p.truncate(i),
                None => return p,
            }
        }
    }

    /// Resolve a dotted name used inside module `scope` to a (canonical) path.
    fn resolve_name(&self, scope: &str, dotted: &str) -> Option<String> {
        let mut parts = dotted.splitn(2, '.');
        let first = parts.next()?;
        let rest = parts.next();
        let module = self.index.get(scope)?;
        let base = if members(module).is_some_and(|m| m.contains_key(first)) {
            format!("{scope}.{first}")
        } else {
            module
                .get("imports")
                .and_then(|i| i.get(first))
                .and_then(Value::as_str)?
                .to_string()
        };
        let full = match rest {
            Some(r) => format!("{base}.{r}"),
            None => base,
        };
        Some(self.resolve_path(&full))
    }

    /// Whether `root` is the root of the analysed package (one of the dump's packages).
    fn is_own(&self, root: &str) -> bool {
        self.roots.iter().any(|r| r == root)
    }

    /// Whether `name`, used inside module `scope`, is a type variable in scope.
    fn is_type_var(&mut self, scope: &str, name: &str) -> bool {
        if self
            .tparams
            .iter()
            .any(|layer| layer.iter().any(|n| n == name))
        {
            return true;
        }
        let module = self.index.get(scope).copied();
        module
            .and_then(members)
            .and_then(|m| m.get(name))
            .is_some_and(is_typevar_decl)
    }

    fn origin_of(&self, scope: &str, dotted: &str) -> (Origin, Option<String>) {
        let head = dotted.split('.').next().unwrap_or("");
        if let Some(path) = self.resolve_name(scope, dotted) {
            if self.index.contains_key(&path) {
                return (Origin::Internal, Some(path));
            }
            let root = path.split('.').next().unwrap_or("");
            if self.is_own(root) {
                return (Origin::Internal, None);
            }
            if STDLIB.contains(&root) {
                return (Origin::Builtin, None);
            }
            return (Origin::External, None);
        }
        if BUILTINS.contains(&dotted) {
            (Origin::Builtin, None)
        } else if self.is_own(head) {
            // Under the package root but not in the dump (subset dump): never External.
            (Origin::Internal, None)
        } else if STDLIB.contains(&head) {
            (Origin::Builtin, None)
        } else {
            (Origin::Unknown, None)
        }
    }

    // ---------------------------------------------------------------- expressions

    fn text(&mut self, e: &Value) -> String {
        match e {
            Value::Null => String::new(),
            Value::String(s) => s.clone(),
            Value::Object(o) => {
                let cls = o.get("cls").and_then(Value::as_str).unwrap_or("");
                let g = |k: &str| o.get(k).cloned().unwrap_or(Value::Null);
                match cls {
                    "ExprName" => g("name").as_str().unwrap_or("").to_string(),
                    "ExprAttribute" => {
                        let vals = g("values");
                        let parts: Vec<String> = vals
                            .as_array()
                            .map(|a| a.iter().map(|v| self.text(v)).collect())
                            .unwrap_or_default();
                        parts.join(".")
                    }
                    "ExprSubscript" => {
                        let l = self.text(&g("left"));
                        let s = g("slice");
                        let inner = self.slice_text(&s);
                        format!("{l}[{inner}]")
                    }
                    "ExprTuple" => {
                        let inner = self.list_text(&g("elements"));
                        if g("implicit").as_bool().unwrap_or(false) {
                            inner
                        } else {
                            format!("({inner})")
                        }
                    }
                    "ExprList" => format!("[{}]", self.list_text(&g("elements"))),
                    "ExprSet" => format!("{{{}}}", self.list_text(&g("elements"))),
                    "ExprDict" => {
                        let keys = g("keys");
                        let vals = g("values");
                        let mut parts = Vec::new();
                        if let (Some(k), Some(v)) = (keys.as_array(), vals.as_array()) {
                            for (kk, vv) in k.iter().zip(v) {
                                if kk.is_null() {
                                    parts.push(format!("**{}", self.text(vv)));
                                } else {
                                    parts.push(format!("{}: {}", self.text(kk), self.text(vv)));
                                }
                            }
                        }
                        format!("{{{}}}", parts.join(", "))
                    }
                    "ExprCall" => {
                        let f = self.text(&g("function"));
                        format!("{f}({})", self.list_text(&g("arguments")))
                    }
                    "ExprKeyword" => {
                        format!(
                            "{}={}",
                            g("name").as_str().unwrap_or(""),
                            self.text(&g("value"))
                        )
                    }
                    "ExprVarPositional" => format!("*{}", self.text(&g("value"))),
                    "ExprVarKeyword" => format!("**{}", self.text(&g("value"))),
                    "ExprLambda" => {
                        let names: Vec<String> = g("parameters")
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .map(|p| {
                                        p.get("name")
                                            .and_then(Value::as_str)
                                            .unwrap_or("")
                                            .to_string()
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        let body = self.text(&g("body"));
                        if names.is_empty() {
                            format!("lambda: {body}")
                        } else {
                            format!("lambda {}: {body}", names.join(", "))
                        }
                    }
                    "ExprBinOp" => format!(
                        "{} {} {}",
                        self.text(&g("left")),
                        g("operator").as_str().unwrap_or(""),
                        self.text(&g("right"))
                    ),
                    "ExprBoolOp" => {
                        let op = format!(" {} ", g("operator").as_str().unwrap_or(""));
                        let parts: Vec<String> = g("values")
                            .as_array()
                            .map(|a| a.iter().map(|v| self.text(v)).collect())
                            .unwrap_or_default();
                        parts.join(&op)
                    }
                    "ExprUnaryOp" => {
                        let op = g("operator").as_str().unwrap_or("").to_string();
                        let sep = if op == "not" { " " } else { "" };
                        format!("{op}{sep}{}", self.text(&g("value")))
                    }
                    "ExprCompare" => {
                        let mut s = self.text(&g("left"));
                        let ops = g("operators");
                        let cmps = g("comparators");
                        if let (Some(o2), Some(c)) = (ops.as_array(), cmps.as_array()) {
                            for (op, c) in o2.iter().zip(c) {
                                s.push_str(&format!(
                                    " {} {}",
                                    op.as_str().unwrap_or(""),
                                    self.text(c)
                                ));
                            }
                        }
                        s
                    }
                    "ExprIfExp" => format!(
                        "{} if {} else {}",
                        self.text(&g("body")),
                        self.text(&g("test")),
                        self.text(&g("orelse"))
                    ),
                    "ExprNamedExpr" => {
                        format!("{} := {}", self.text(&g("target")), self.text(&g("value")))
                    }
                    "ExprSlice" => format!(
                        "{}:{}{}",
                        self.text(&g("lower")),
                        self.text(&g("upper")),
                        if g("step").is_null() {
                            String::new()
                        } else {
                            format!(":{}", self.text(&g("step")))
                        }
                    ),
                    "ExprJoinedStr" => {
                        let parts: Vec<String> = g("values")
                            .as_array()
                            .map(|a| a.iter().map(|v| self.text(v)).collect())
                            .unwrap_or_default();
                        format!("f{}", parts.join(""))
                    }
                    "ExprFormatted" => format!("{{{}}}", self.text(&g("value"))),
                    other => {
                        self.unsupported.insert(other.to_string());
                        format!("<{other}>")
                    }
                }
            }
            other => other.to_string(),
        }
    }

    fn list_text(&mut self, v: &Value) -> String {
        let parts: Vec<String> = v
            .as_array()
            .map(|a| a.iter().map(|x| self.text(x)).collect())
            .unwrap_or_default();
        parts.join(", ")
    }

    fn slice_text(&mut self, s: &Value) -> String {
        if s.get("cls").and_then(Value::as_str) == Some("ExprTuple") {
            self.list_text(&s["elements"])
        } else {
            self.text(s)
        }
    }

    /// Build a `TypeRef` from an annotation (expression tree or plain string).
    fn type_ref(&mut self, scope: &str, e: &Value) -> Option<TypeRef> {
        if e.is_null() {
            return None;
        }
        if let Some(s) = e.as_str() {
            let t = if is_quoted(s) {
                unquote(s)
            } else {
                s.trim().to_string()
            };
            let head: String = t
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
                .collect();
            let mut r = TypeRef::text(t.clone());
            if !head.is_empty() && (head.len() == t.len() || t[head.len()..].starts_with('[')) {
                if head == t && self.is_type_var(scope, &head) {
                    r.origin = Origin::TypeParam;
                } else {
                    let (o, tg) = self.origin_of(scope, &head);
                    r.origin = o;
                    r.target = tg;
                }
            }
            if t == "None"
                || t.starts_with("Optional[")
                || t.contains("| None")
                || t.contains("None |")
            {
                r.nullable = Some(true);
            }
            return Some(r);
        }
        let cls = e.get("cls").and_then(Value::as_str).unwrap_or("");
        let text = self.text(e);
        let mut r = TypeRef::text(text.clone());
        match cls {
            "ExprName" | "ExprAttribute" => {
                if cls == "ExprName" && self.is_type_var(scope, &text) {
                    r.origin = Origin::TypeParam;
                } else {
                    let (o, tg) = self.origin_of(scope, &text);
                    r.origin = o;
                    r.target = tg;
                }
                if text == "None" {
                    r.nullable = Some(true);
                }
            }
            "ExprSubscript" => {
                let left = &e["left"];
                let lt = self.text(left);
                let (o, tg) = self.origin_of(scope, &lt);
                r.origin = o;
                r.target = tg;
                let last = last_seg(&lt).to_string();
                if last != "Literal" {
                    let s = &e["slice"];
                    let elems: Vec<Value> =
                        if s.get("cls").and_then(Value::as_str) == Some("ExprTuple") {
                            s["elements"].as_array().cloned().unwrap_or_default()
                        } else {
                            vec![s.clone()]
                        };
                    for el in &elems {
                        if let Some(t) = self.type_ref(scope, el) {
                            r.args.push(t);
                        }
                    }
                }
                match last.as_str() {
                    "Optional" => r.nullable = Some(true),
                    "Union" if r.args.iter().any(|a| a.text == "None") => r.nullable = Some(true),
                    _ => {}
                }
            }
            "ExprBinOp" if e["operator"].as_str() == Some("|") => {
                let mut flat = Vec::new();
                flatten_union(e, &mut flat);
                for el in &flat {
                    if let Some(t) = self.type_ref(scope, el) {
                        r.args.push(t);
                    }
                }
                if r.args.iter().any(|a| a.text == "None") {
                    r.nullable = Some(true);
                }
            }
            _ => {}
        }
        Some(r)
    }

    // ---------------------------------------------------------------- visibility helpers

    fn exports_of(&mut self, module: &Value) -> Option<Vec<String>> {
        if let Some(arr) = module.get("exports").and_then(Value::as_array) {
            return Some(arr.iter().map(|x| unquote(&self.text(x))).collect());
        }
        let all = members(module)?.get("__all__")?;
        let v = all.get("value")?;
        let elems = v.get("elements")?.as_array()?;
        Some(elems.iter().map(|x| unquote(&self.text(x))).collect())
    }

    // ---------------------------------------------------------------- emission

    fn emit_module(&mut self, path: &str, node: &'a Value, parent: Option<&str>, public: bool) {
        let name = last_seg(path).to_string();
        let mut s = Symbol::new(path, Kind::Package, &name);
        s.parent = parent.map(String::from);
        s.visibility = vis(public);
        s.internal = underscore_private(&name);
        s.docs = docs_of(node);
        let exports = self.exports_of(node);
        if let Some(ex) = &exports {
            s.ext.insert("all".into(), Value::from(ex.clone()));
        }
        stash(&mut s, node);
        if let Some(all) = members(node).and_then(|m| m.get("__all__")) {
            s.ext.insert("__all__".into(), all.clone());
        }
        self.out.push(s);
        let Some(m) = members(node) else { return };
        for (n, c) in m {
            if n == "__all__" {
                continue;
            }
            let cpath = format!("{path}.{n}");
            let k = kind_of(c);
            let member_public = if k == "module" {
                !underscore_private(n)
            } else if let Some(ex) = &exports {
                ex.iter().any(|e| e == n)
            } else {
                k != "alias" && !underscore_private(n)
            };
            self.emit_member(
                &cpath,
                c,
                path,
                path,
                public && member_public,
                MemberCx::Module,
            );
        }
    }

    fn emit_member(
        &mut self,
        path: &str,
        node: &'a Value,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) {
        match kind_of(node) {
            "module" => self.emit_module(path, node, Some(parent), public),
            "class" => self.emit_class(path, node, parent, scope, public),
            "function" => {
                let mut s = self.function_symbol(path, node, parent, scope, public, cx);
                stash(&mut s, node);
                self.out.push(s);
            }
            "attribute" => {
                let mut s = self.attribute_symbol(path, node, parent, scope, public, cx);
                stash(&mut s, node);
                self.out.push(s);
            }
            "type alias" | "type-alias" | "typealias" => {
                let mut s = base_symbol(path, Kind::TypeAlias, node, parent, public);
                self.tparams.push(tparam_names(node));
                s.ty = self.type_ref(scope, &node["value"]);
                s.type_params = self.type_params(scope, node);
                self.tparams.pop();
                stash(&mut s, node);
                self.out.push(s);
            }
            "alias" => {
                let mut s = self.alias_symbol(path, node, parent, public);
                stash(&mut s, node);
                self.out.push(s);
            }
            other => self.unresolved.push(Unresolved {
                symbol: Some(path.to_string()),
                reason: format!("unknown griffe member kind `{other}`"),
            }),
        }
    }

    fn type_params(&mut self, scope: &str, node: &Value) -> Vec<TypeParam> {
        let Some(arr) = node.get("type_parameters").and_then(Value::as_array) else {
            return vec![];
        };
        arr.iter()
            .map(|p| {
                let name = p["name"].as_str().unwrap_or("").to_string();
                let name = match p["kind"].as_str() {
                    Some("type-var-tuple") => format!("*{name}"),
                    Some("param-spec") => format!("**{name}"),
                    _ => name,
                };
                let mut bounds = Vec::new();
                if let Some(b) = self.type_ref(scope, &p["bound"]) {
                    bounds.push(b);
                }
                if let Some(cs) = p["constraints"].as_array() {
                    for c in cs {
                        if let Some(b) = self.type_ref(scope, c) {
                            bounds.push(b);
                        }
                    }
                }
                TypeParam {
                    name,
                    bounds,
                    variance: None,
                    default: self.type_ref(scope, &p["default"]),
                }
            })
            .collect()
    }

    fn decorators(&mut self, node: &Value) -> Vec<Value> {
        node.get("decorators")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|d| d.get("value").cloned().unwrap_or(Value::Null))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn deprecation(&mut self, decs: &[Value], docs: Option<&str>) -> Option<Deprecation> {
        for d in decs {
            let (func, args) = if d.get("cls").and_then(Value::as_str) == Some("ExprCall") {
                (
                    self.text(&d["function"]),
                    d["arguments"].as_array().cloned().unwrap_or_default(),
                )
            } else {
                (self.text(d), vec![])
            };
            if last_seg(&func) != "deprecated" {
                continue;
            }
            let mut dep = Deprecation {
                message: None,
                since: None,
                for_removal: false,
            };
            for (i, a) in args.iter().enumerate() {
                if a.get("cls").and_then(Value::as_str) == Some("ExprKeyword") {
                    let v = self.text(&a["value"]);
                    match a["name"].as_str() {
                        Some("reason") | Some("message") => dep.message = Some(unquote(&v)),
                        Some("version") | Some("since") => dep.since = Some(unquote(&v)),
                        _ => {}
                    }
                } else if i == 0 {
                    let v = self.text(a);
                    if is_quoted(&v) {
                        dep.message = Some(unquote(&v));
                    }
                }
            }
            return Some(dep);
        }
        let docs = docs?;
        let mut lines = docs.lines();
        while let Some(l) = lines.next() {
            if let Some(rest) = l.trim().strip_prefix(".. deprecated::") {
                let since = rest.trim();
                let msg: Vec<&str> = lines
                    .by_ref()
                    .take_while(|l| !l.trim().is_empty() || false)
                    .map(str::trim)
                    .collect();
                return Some(Deprecation {
                    message: if msg.is_empty() {
                        None
                    } else {
                        Some(msg.join(" "))
                    },
                    since: if since.is_empty() {
                        None
                    } else {
                        Some(since.to_string())
                    },
                    for_removal: false,
                });
            }
        }
        None
    }

    fn class_kind(&mut self, node: &Value, scope: &str, depth: u32) -> Kind {
        let bases = node
            .get("bases")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for b in &bases {
            let bt = self.text(b.get("left").unwrap_or(b));
            let resolved = self.resolve_name(scope, &bt).unwrap_or_else(|| bt.clone());
            match last_seg(&resolved) {
                "Protocol" => return Kind::Protocol,
                "Enum" | "IntEnum" | "StrEnum" | "Flag" | "IntFlag" | "ReprEnum" => {
                    return Kind::Enum;
                }
                "NamedTuple" | "TypedDict" => return Kind::Struct,
                _ => {}
            }
            if depth < 16
                && let Some(bn) = self.index.get(&resolved).copied()
                && kind_of(bn) == "class"
            {
                let bscope = self.module_of(&resolved);
                if self.class_kind(bn, &bscope, depth + 1) == Kind::Enum {
                    return Kind::Enum;
                }
            }
        }
        Kind::Class
    }

    fn emit_class(&mut self, path: &str, node: &'a Value, parent: &str, scope: &str, public: bool) {
        self.tparams.push(tparam_names(node));
        let kind = self.class_kind(node, scope, 0);
        let mut s = base_symbol(path, kind, node, parent, public);
        s.type_params = self.type_params(scope, node);
        let decs = self.decorators(node);
        for d in &decs {
            let t = self.text(d);
            s.annotations.push(t);
        }
        s.deprecated = self.deprecation(&decs, s.docs.as_deref());
        if has_dec(self, &decs, "final") {
            s.modifiers.push("final".into());
        }
        if has_dec(self, &decs, "dataclass") || labels(node).contains(&"dataclass") {
            s.modifiers.push("dataclass".into());
        }
        let bases = node
            .get("bases")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for b in &bases {
            let relation = if b.get("cls").and_then(Value::as_str) == Some("ExprKeyword") {
                "metaclass"
            } else {
                "extends"
            };
            let target = if relation == "metaclass" {
                b["value"].clone()
            } else {
                b.clone()
            };
            if let Some(t) = self.type_ref(scope, &target) {
                s.supertypes.push(Supertype {
                    relation: relation.into(),
                    ty: t,
                });
            }
        }
        s.modifiers.sort();
        s.modifiers.dedup();
        put_labels(&mut s, node);
        stash(&mut s, node);
        self.out.push(s);

        let is_enum = kind == Kind::Enum;
        let mut seen: BTreeSet<String> = BTreeSet::new();
        if let Some(m) = members(node) {
            for (n, c) in m {
                seen.insert(n.clone());
                let cpath = format!("{path}.{n}");
                let member_public = public && !underscore_private(n) && !(kind_of(c) == "alias");
                let cx = MemberCx::Class {
                    enum_class: is_enum,
                };
                self.emit_member(&cpath, c, path, scope, member_public, cx);
            }
        }
        // inherited members via bases resolvable in the dump
        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(path.to_string());
        self.inherit(
            path,
            node,
            scope,
            public,
            is_enum,
            &mut seen,
            &mut visited,
            0,
        );
        self.tparams.pop();
    }

    #[allow(clippy::too_many_arguments)]
    fn inherit(
        &mut self,
        class_path: &str,
        node: &Value,
        scope: &str,
        public: bool,
        is_enum: bool,
        seen: &mut BTreeSet<String>,
        visited: &mut BTreeSet<String>,
        depth: u32,
    ) {
        if depth > 16 {
            return;
        }
        let bases = node
            .get("bases")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for b in &bases {
            if b.get("cls").and_then(Value::as_str) == Some("ExprKeyword") {
                continue;
            }
            let bt = self.text(b.get("left").unwrap_or(b));
            let Some(resolved) = self.resolve_name(scope, &bt) else {
                continue;
            };
            let Some(bn) = self.index.get(&resolved).copied() else {
                continue;
            };
            if kind_of(bn) != "class" || !visited.insert(resolved.clone()) {
                continue;
            }
            let bscope = self.module_of(&resolved);
            if let Some(m) = members(bn) {
                for (n, c) in m {
                    let k = kind_of(c);
                    if seen.contains(n) || !(k == "function" || k == "attribute") {
                        continue;
                    }
                    if underscore_private(n) || (is_dunder(n) && n != "__init__") {
                        continue;
                    }
                    seen.insert(n.clone());
                    let cpath = format!("{class_path}.{n}");
                    let start = self.out.len();
                    let cx = MemberCx::Class {
                        enum_class: is_enum,
                    };
                    // the base's type parameters are the ones its members are written in
                    self.tparams.push(tparam_names(bn));
                    self.emit_member(&cpath, c, class_path, &bscope, public, cx);
                    self.tparams.pop();
                    for s in &mut self.out[start..] {
                        s.ext.insert(
                            "inherited_from".into(),
                            Value::from(format!("{resolved}.{n}")),
                        );
                    }
                }
            }
            self.inherit(
                class_path,
                bn,
                &bscope,
                public,
                is_enum,
                seen,
                visited,
                depth + 1,
            );
        }
    }

    fn function_symbol(
        &mut self,
        path: &str,
        node: &Value,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) -> Symbol {
        let in_class = matches!(cx, MemberCx::Class { .. });
        self.tparams.push(tparam_names(node));
        let name = last_seg(path);
        let lbl = labels(node);
        let decs = self.decorators(node);
        let dec_names: Vec<String> = decs
            .iter()
            .map(|d| {
                let f = if d.get("cls").and_then(Value::as_str) == Some("ExprCall") {
                    d["function"].clone()
                } else {
                    d.clone()
                };
                last_seg(&self.text(&f)).to_string()
            })
            .collect();
        let has = |n: &str| dec_names.iter().any(|d| d == n);
        let is_property = lbl.contains(&"property") || has("property") || has("cached_property");
        let kind = if is_property {
            Kind::Property
        } else if in_class && name == "__init__" {
            Kind::Constructor
        } else if in_class {
            Kind::Method
        } else {
            Kind::Function
        };
        let mut s = base_symbol(path, kind, node, parent, public);
        for d in &decs {
            let t = self.text(d);
            s.annotations.push(t);
        }
        for (cond, m) in [
            (lbl.contains(&"async"), "async"),
            (
                lbl.contains(&"classmethod") || has("classmethod"),
                "classmethod",
            ),
            (
                lbl.contains(&"staticmethod") || has("staticmethod"),
                "static",
            ),
            (
                lbl.contains(&"abstractmethod") || has("abstractmethod"),
                "abstract",
            ),
            (has("final"), "final"),
            (has("override"), "override"),
            (has("cached_property"), "cached"),
        ] {
            if cond {
                s.modifiers.push(m.to_string());
            }
        }
        s.modifiers.sort();
        s.modifiers.dedup();
        s.type_params = self.type_params(scope, node);
        s.deprecated = self.deprecation(&decs, s.docs.as_deref());
        if has("overload") {
            self.unresolved.push(Unresolved {
                symbol: Some(path.to_string()),
                reason: "@overload stubs are collapsed by griffe; overload set not recoverable"
                    .into(),
            });
        }
        if dec_names.iter().any(|d| d == "setter") {
            s.ext.insert("has_setter".into(), Value::Bool(true));
        }
        let returns = self.type_ref(scope, &node["returns"]);
        if is_property {
            s.ty = returns;
        } else {
            let drop_first = in_class && !s.modifiers.iter().any(|m| m == "static");
            let mut params = Vec::new();
            for (i, p) in node
                .get("parameters")
                .and_then(Value::as_array)
                .map(|a| a.as_slice())
                .unwrap_or(&[])
                .iter()
                .enumerate()
            {
                if i == 0 && drop_first {
                    continue;
                }
                let kind = match p["kind"].as_str() {
                    Some("positional-only") => ParamKind::PositionalOnly,
                    Some("keyword-only") => ParamKind::KeywordOnly,
                    Some("variadic positional") => ParamKind::Variadic,
                    Some("variadic keyword") => ParamKind::KeywordVariadic,
                    _ => ParamKind::Positional,
                };
                let default = match &p["default"] {
                    Value::Null => None,
                    d => Some(self.text(d)),
                };
                let optional = default.is_some()
                    || matches!(kind, ParamKind::Variadic | ParamKind::KeywordVariadic);
                params.push(Param {
                    name: p["name"].as_str().unwrap_or("").to_string(),
                    kind,
                    ty: self.type_ref(scope, &p["annotation"]),
                    optional,
                    default,
                });
            }
            s.signature = Some(Signature {
                params,
                returns,
                throws: vec![],
            });
        }
        put_labels(&mut s, node);
        self.tparams.pop();
        s
    }

    fn attribute_symbol(
        &mut self,
        path: &str,
        node: &Value,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) -> Symbol {
        let name = last_seg(path);
        let lbl = labels(node);
        let in_class = matches!(cx, MemberCx::Class { .. });
        let enum_class = matches!(cx, MemberCx::Class { enum_class: true });
        let annotation = node.get("annotation").cloned().unwrap_or(Value::Null);
        let mut ty = self.type_ref(scope, &annotation);
        let mut modifiers = Vec::new();
        let mut type_alias = false;
        if let Some(t) = &ty {
            let head = last_seg(t.text.split('[').next().unwrap_or(""));
            match head {
                "ClassVar" | "Final" | "ReadOnly" => {
                    modifiers.push(
                        match head {
                            "ClassVar" => "classvar",
                            "Final" => "final",
                            _ => "readonly",
                        }
                        .to_string(),
                    );
                    ty = if t.args.len() == 1 {
                        Some(t.args[0].clone())
                    } else {
                        None
                    };
                }
                "TypeAlias" => type_alias = true,
                _ => {}
            }
        }
        let upper = name.chars().any(|c| c.is_ascii_uppercase())
            && name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        let kind = if type_alias {
            Kind::TypeAlias
        } else if enum_class && !underscore_private(name) && lbl.contains(&"class-attribute") {
            Kind::EnumCase
        } else if modifiers.iter().any(|m| m == "final") || upper {
            Kind::Constant
        } else if in_class {
            Kind::Field
        } else {
            Kind::Variable
        };
        let mut s = base_symbol(path, kind, node, parent, public);
        let value = node.get("value").cloned().unwrap_or(Value::Null);
        if type_alias {
            ty = self.type_ref(scope, &value);
        } else if !value.is_null() {
            s.value = Some(self.text(&value));
        }
        s.ty = ty;
        s.modifiers = modifiers;
        let decs = self.decorators(node);
        s.deprecated = self.deprecation(&decs, s.docs.as_deref());
        put_labels(&mut s, node);
        s
    }

    fn alias_symbol(&mut self, path: &str, node: &Value, parent: &str, public: bool) -> Symbol {
        let name = last_seg(path);
        let raw = node
            .get("target_path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let resolved = self.resolve_path(&raw);
        let target = self.index.get(&resolved).copied();
        let kind = match target.map(kind_of) {
            Some("class") => {
                let t = target.unwrap();
                let sc = self.module_of(&resolved);
                self.class_kind(t, &sc, 0)
            }
            Some("function") => Kind::Function,
            Some("attribute") => Kind::Variable,
            Some("module") => Kind::Package,
            _ => Kind::Other,
        };
        let mut s = Symbol::new(path, kind, name);
        s.parent = Some(parent.to_string());
        s.visibility = vis(public);
        s.internal = underscore_private(name);
        s.ext
            .insert("alias_of".into(), Value::from(resolved.clone()));
        if resolved != raw {
            s.ext.insert("alias_target".into(), Value::from(raw));
        }
        if target.is_none() {
            let root = resolved.split('.').next().unwrap_or("");
            let origin = if self.is_own(root) {
                "internal"
            } else if STDLIB.contains(&root) {
                "builtin"
            } else {
                "external"
            };
            s.ext.insert("target_origin".into(), Value::from(origin));
            if public {
                self.unresolved.push(Unresolved {
                    symbol: Some(path.to_string()),
                    reason: format!(
                        "public alias targets `{resolved}` outside the dump; kind unknown"
                    ),
                });
            }
        }
        s
    }
}

#[derive(Clone, Copy)]
enum MemberCx {
    Module,
    Class { enum_class: bool },
}

fn flatten_union(e: &Value, out: &mut Vec<Value>) {
    if e.get("cls").and_then(Value::as_str) == Some("ExprBinOp")
        && e["operator"].as_str() == Some("|")
    {
        flatten_union(&e["left"], out);
        flatten_union(&e["right"], out);
    } else {
        out.push(e.clone());
    }
}

fn has_dec(cx: &mut Ctx, decs: &[Value], name: &str) -> bool {
    decs.iter().any(|d| {
        let f = if d.get("cls").and_then(Value::as_str) == Some("ExprCall") {
            d["function"].clone()
        } else {
            d.clone()
        };
        last_seg(&cx.text(&f)) == name
    })
}

fn vis(public: bool) -> Visibility {
    if public {
        Visibility::Public
    } else {
        Visibility::Private
    }
}

fn labels(node: &Value) -> Vec<&str> {
    node.get("labels")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

fn put_labels(s: &mut Symbol, node: &Value) {
    let l = labels(node);
    if !l.is_empty() {
        s.ext.insert("labels".into(), Value::from(l));
    }
}

/// Keep every raw griffe field of `node` (except the member tree, which becomes symbols) under
/// an `ext` key of the same name, so nothing in the input is lost. Existing keys win.
fn stash(s: &mut Symbol, node: &Value) {
    if let Some(o) = node.as_object() {
        for (k, v) in o {
            if k != "members" {
                s.ext.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
    }
}

fn docs_of(node: &Value) -> Option<String> {
    node.get("docstring")
        .and_then(|d| d.get("value"))
        .and_then(Value::as_str)
        .map(String::from)
}

fn base_symbol(path: &str, kind: Kind, node: &Value, parent: &str, public: bool) -> Symbol {
    let name = last_seg(path);
    let mut s = Symbol::new(path, kind, name);
    s.parent = Some(parent.to_string());
    s.visibility = vis(public);
    s.internal = underscore_private(name);
    s.docs = docs_of(node);
    s
}

/// Reads the mkdocstrings-python pages into the dump shape [`adapt_value`] reads. Each module
/// object becomes a `module` node, classes and functions nest under their module, and a
/// signature is split into parameter records (their annotations and defaults stay text).
mod html {
    use super::*;
    use scraper::{ElementRef, Html, Selector};
    use serde_json::{Map, json};

    fn sel(s: &str) -> Selector {
        Selector::parse(s).expect("static selector")
    }

    fn has_class(e: &ElementRef, c: &str) -> bool {
        e.value()
            .attr("class")
            .is_some_and(|v| v.split_whitespace().any(|x| x == c))
    }

    fn text_of(e: ElementRef) -> String {
        e.text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn is_object(e: &ElementRef) -> bool {
        has_class(e, "doc-object")
    }

    /// The object kind of a `div.doc-object`, or `None` for objects the adapter does not read.
    fn kind_of_object(e: &ElementRef) -> Option<&'static str> {
        [
            ("doc-module", "module"),
            ("doc-class", "class"),
            ("doc-function", "function"),
            ("doc-attribute", "attribute"),
        ]
        .into_iter()
        .find(|(c, _)| has_class(e, c))
        .map(|(_, k)| k)
    }

    /// Objects under `el` that are not inside another object, in document order.
    fn child_objects<'a>(el: ElementRef<'a>, out: &mut Vec<ElementRef<'a>>) {
        for child in el.children() {
            if let Some(c) = ElementRef::wrap(child) {
                if is_object(&c) {
                    out.push(c);
                } else {
                    child_objects(c, out);
                }
            }
        }
    }

    fn heading<'a>(el: &ElementRef<'a>) -> Option<ElementRef<'a>> {
        el.children()
            .filter_map(ElementRef::wrap)
            .find(|c| matches!(c.value().name(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6"))
    }

    fn contents<'a>(el: &ElementRef<'a>) -> Option<ElementRef<'a>> {
        el.children()
            .filter_map(ElementRef::wrap)
            .find(|c| has_class(c, "doc-contents"))
    }

    /// The dotted path of an object: the anchor before a module's heading, else the heading id.
    fn object_path(el: &ElementRef, kind: &str) -> Option<String> {
        if kind == "module"
            && let Some(a) = el
                .children()
                .filter_map(ElementRef::wrap)
                .find(|c| c.value().name() == "a" && c.value().attr("id").is_some())
        {
            return a.value().attr("id").map(String::from);
        }
        heading(el)?.value().attr("id").map(String::from)
    }

    /// Rendered docstring text: the paragraphs and lists of the object, without its tables,
    /// section titles, base line or nested objects.
    fn docs_of(el: &ElementRef) -> Option<String> {
        let c = contents(el)?;
        let mut parts = vec![];
        for child in c.children().filter_map(ElementRef::wrap) {
            if is_object(&child)
                || has_class(&child, "doc-children")
                || has_class(&child, "doc-class-bases")
                || child.value().name() == "table"
                || child.select(&sel(".doc-section-title")).next().is_some()
            {
                continue;
            }
            let t = text_of(child);
            if !t.is_empty() {
                parts.push(t);
            }
        }
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }

    /// The base classes as the page writes them (aliases are already resolved by the renderer).
    fn bases_of(el: &ElementRef) -> Vec<String> {
        let Some(c) = contents(el) else {
            return vec![];
        };
        c.children()
            .filter_map(ElementRef::wrap)
            .filter(|p| has_class(p, "doc-class-bases"))
            .flat_map(|p| p.select(&sel("code")).map(text_of).collect::<Vec<_>>())
            .collect()
    }

    /// Byte offsets of the characters of `s` that sit outside brackets and string literals.
    fn top_starts(s: &str) -> Vec<usize> {
        let mut out = vec![];
        let mut depth = 0i32;
        let mut quote: Option<char> = None;
        let mut escaped = false;
        for (i, c) in s.char_indices() {
            if let Some(q) = quote {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
                continue;
            }
            if depth == 0 {
                out.push(i);
            }
            match c {
                '\'' | '"' => quote = Some(c),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
        }
        out
    }

    fn find_top(s: &str, pat: &str) -> Option<usize> {
        top_starts(s).into_iter().find(|&i| s[i..].starts_with(pat))
    }

    fn split_top_commas(s: &str) -> Vec<&str> {
        let mut out = vec![];
        let mut start = 0;
        for i in top_starts(s) {
            if s[i..].starts_with(',') {
                out.push(&s[start..i]);
                start = i + 1;
            }
        }
        out.push(&s[start..]);
        out
    }

    /// Offset of the bracket that closes the one at `open`.
    fn matching_close(s: &str, open: usize) -> Option<usize> {
        let mut depth = 0i32;
        let mut quote: Option<char> = None;
        let mut escaped = false;
        for (i, c) in s[open..].char_indices() {
            if let Some(q) = quote {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
                continue;
            }
            match c {
                '\'' | '"' => quote = Some(c),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(open + i);
                    }
                }
                _ => {}
            }
        }
        None
    }

    struct RawParam {
        name: String,
        kind: &'static str,
        ann: Option<String>,
        default: Option<String>,
    }

    fn raw_param(text: &str, kind: &'static str) -> RawParam {
        let (head, default) = match find_top(text, "=") {
            Some(i) => (&text[..i], Some(text[i + 1..].trim().to_string())),
            None => (text, None),
        };
        let (name, ann) = match find_top(head, ":") {
            Some(i) => (&head[..i], Some(head[i + 1..].trim().to_string())),
            None => (head, None),
        };
        RawParam {
            name: name.trim().to_string(),
            kind,
            ann: ann.filter(|a| !a.is_empty()),
            default: default.filter(|d| !d.is_empty()),
        }
    }

    /// Parameters of a rendered signature. A `/` marks the parameters before it as
    /// positional-only, a bare `*` or `*name` makes the rest keyword-only.
    fn parse_params(inside: &str) -> Vec<RawParam> {
        let mut out: Vec<RawParam> = vec![];
        let mut keyword_only = false;
        for piece in split_top_commas(inside) {
            let p = piece.trim();
            if p.is_empty() {
                continue;
            }
            if p == "/" {
                for q in out.iter_mut().filter(|q| q.kind == "positional or keyword") {
                    q.kind = "positional-only";
                }
            } else if p == "*" {
                keyword_only = true;
            } else if let Some(rest) = p.strip_prefix("**") {
                out.push(raw_param(rest, "variadic keyword"));
            } else if let Some(rest) = p.strip_prefix('*') {
                out.push(raw_param(rest, "variadic positional"));
                keyword_only = true;
            } else {
                let kind = if keyword_only {
                    "keyword-only"
                } else {
                    "positional or keyword"
                };
                out.push(raw_param(p, kind));
            }
        }
        out
    }

    /// `name(params) -> returns` as a function heading is rendered.
    fn parse_callable(sig: &str) -> (Vec<RawParam>, Option<String>) {
        let Some(open) = sig.find('(') else {
            return (vec![], None);
        };
        let Some(close) = matching_close(sig, open) else {
            return (vec![], None);
        };
        let returns = sig[close + 1..]
            .trim()
            .strip_prefix("->")
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());
        (parse_params(&sig[open + 1..close]), returns)
    }

    /// `name: annotation = value`, `name: annotation`, `name = value` or `name`.
    fn parse_attribute(sig: &str) -> (Option<String>, Option<String>) {
        let (head, value) = match find_top(sig, "=") {
            Some(i) => (
                sig[..i].trim(),
                Some(sig[i + 1..].trim().to_string()).filter(|v| !v.is_empty()),
            ),
            None => (sig.trim(), None),
        };
        let ann = find_top(head, ":")
            .map(|i| head[i + 1..].trim().to_string())
            .filter(|a| !a.is_empty());
        (ann, value)
    }

    fn last_name(path: &str) -> &str {
        path.rsplit('.').next().unwrap_or(path)
    }

    /// One object as the dump holds it.
    #[derive(Default)]
    struct Item {
        kind: &'static str,
        labels: Vec<String>,
        docs: Option<String>,
        bases: Vec<String>,
        params: Vec<RawParam>,
        returns: Option<String>,
        annotation: Option<String>,
        value: Option<String>,
        members: BTreeMap<String, Item>,
    }

    impl Item {
        fn stub_module() -> Self {
            Item {
                kind: "module",
                ..Default::default()
            }
        }

        fn to_value(&self, name: &str) -> Value {
            let opt = |v: &Option<String>| v.clone().map(Value::from).unwrap_or(Value::Null);
            let mut m = Map::new();
            m.insert("kind".into(), Value::from(self.kind));
            m.insert("name".into(), Value::from(name));
            if !self.labels.is_empty() {
                m.insert("labels".into(), Value::from(self.labels.clone()));
            }
            if let Some(d) = &self.docs {
                m.insert("docstring".into(), json!({ "value": d }));
            }
            match self.kind {
                "class" => {
                    m.insert("bases".into(), Value::from(self.bases.clone()));
                }
                "function" => {
                    let params = self
                        .params
                        .iter()
                        .map(|p| {
                            json!({
                                "name": p.name,
                                "kind": p.kind,
                                "annotation": opt(&p.ann),
                                "default": opt(&p.default),
                            })
                        })
                        .collect();
                    m.insert("parameters".into(), Value::Array(params));
                    m.insert("returns".into(), opt(&self.returns));
                }
                "attribute" => {
                    m.insert("annotation".into(), opt(&self.annotation));
                    m.insert("value".into(), opt(&self.value));
                }
                _ => {}
            }
            if !self.members.is_empty() {
                let members: Map<String, Value> = self
                    .members
                    .iter()
                    .map(|(n, c)| (n.clone(), c.to_value(n)))
                    .collect();
                m.insert("members".into(), Value::Object(members));
            }
            Value::Object(m)
        }
    }

    /// Reads one `div.doc-object` (and, recursively, its members). Returns its dotted path.
    fn read_object(el: ElementRef, in_class: bool) -> Option<(String, Item)> {
        let kind = kind_of_object(&el)?;
        let path = object_path(&el, kind)?;
        let (sig, labels) = match heading(&el) {
            Some(h) => (
                h.select(&sel("code"))
                    .next()
                    .map(text_of)
                    .unwrap_or_default(),
                h.select(&sel("span.doc-labels small.doc-label"))
                    .map(text_of)
                    .collect::<Vec<_>>(),
            ),
            None => (String::new(), vec![]),
        };
        let mut item = Item {
            kind,
            labels: labels.clone(),
            docs: docs_of(&el),
            ..Default::default()
        };
        match kind {
            "class" => item.bases = bases_of(&el),
            "function" => {
                let (params, returns) = parse_callable(&sig);
                item.params = params;
                item.returns = returns;
                // The renderer drops `self`/`cls`; the adapter drops the first parameter of a
                // non-static method, so the placeholder goes back in front.
                if in_class && !labels.iter().any(|l| l == "staticmethod") {
                    item.params.insert(
                        0,
                        RawParam {
                            name: "self".into(),
                            kind: "positional or keyword",
                            ann: None,
                            default: None,
                        },
                    );
                }
            }
            "attribute" if labels.iter().any(|l| l == "property") => {
                item.kind = "function";
                item.returns = parse_attribute(&sig).0;
            }
            "attribute" => {
                let (ann, value) = parse_attribute(&sig);
                item.annotation = ann;
                item.value = value;
            }
            _ => {}
        }
        if matches!(kind, "module" | "class") {
            let mut kids = vec![];
            child_objects(el, &mut kids);
            for kid in kids {
                if let Some((p, child)) = read_object(kid, kind == "class") {
                    item.members.insert(last_name(&p).to_string(), child);
                }
            }
        }
        Some((path, item))
    }

    /// Puts `item` at `path`, creating module stubs for the path's ancestors. A module read
    /// from its own page keeps the members a sibling page already placed under it.
    fn place(roots: &mut BTreeMap<String, Item>, path: &str, item: Item) {
        let segs: Vec<&str> = path.split('.').collect();
        let (last, ancestors) = segs.split_last().expect("split yields one segment");
        let mut level = roots;
        for seg in ancestors {
            level = &mut level
                .entry((*seg).to_string())
                .or_insert_with(Item::stub_module)
                .members;
        }
        let slot = level
            .entry((*last).to_string())
            .or_insert_with(Item::stub_module);
        let kept = std::mem::take(&mut slot.members);
        *slot = item;
        for (name, child) in kept {
            slot.members.entry(name).or_insert(child);
        }
    }

    pub(super) fn dump(pages: &[&str]) -> Result<Value> {
        if pages.is_empty() {
            bail!("no python HTML pages given");
        }
        let mut roots: BTreeMap<String, Item> = BTreeMap::new();
        for page in pages {
            let doc = Html::parse_document(page);
            let mut objects = vec![];
            child_objects(doc.root_element(), &mut objects);
            for el in objects {
                if kind_of_object(&el) != Some("module") {
                    continue;
                }
                if let Some((path, item)) = read_object(el, false) {
                    place(&mut roots, &path, item);
                }
            }
        }
        if roots.is_empty() {
            bail!(
                "no mkdocstrings-python module pages among the inputs (div.doc-object.doc-module)"
            );
        }
        Ok(Value::Object(
            roots
                .iter()
                .map(|(n, m)| (n.clone(), m.to_value(n)))
                .collect(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!(
        "../../../languages/python/fixtures/samples/zitadel_client.griffe.sample.json"
    );

    fn snap() -> Snapshot {
        adapt(SAMPLE).unwrap()
    }

    /// A page shaped like mkdocstrings-python's output for module `pkg`: a constant, a
    /// positional-only function, a class with bases, a method, a static method and a property.
    const HTML_PAGE: &str = r##"<html><body>
<div class="doc doc-object doc-module">
<a id="pkg"></a>
<h1 id="pkg_1">pkg</h1>
<div class="doc doc-contents first"><p>Module doc.</p>
<div class="doc doc-children">
<div class="doc doc-object doc-attribute">
<h2 id="pkg.LIMIT" class="doc doc-heading"><code class="highlight language-python">LIMIT: int = 5</code>
<span class="doc doc-labels"><small class="doc doc-label doc-label-module-attribute"><code>module-attribute</code></small></span></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.pos" class="doc doc-heading"><code class="highlight language-python">pos(a: int, /, b=None, *, c: float = 1.5) -&gt; str</code></h2>
<div class="doc doc-contents "><p>Positional.</p></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.spread" class="doc doc-heading"><code class="highlight language-python">spread(a, *rest: int, k: str = &#39;x&#39;, **kw: str)</code></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-class">
<h2 id="pkg.Base" class="doc doc-heading"><code>Base</code></h2>
<div class="doc doc-contents ">
<p class="doc doc-class-bases">Bases: <code><span title="">ValueError</span></code>, <code><span title="">Mixin</span></code></p>
<div class="doc doc-children">
<div class="doc doc-object doc-function">
<h3 id="pkg.Base.method" class="doc doc-heading"><code class="highlight language-python">method(value: int = 2) -&gt; None</code></h3>
<div class="doc doc-contents "><p>Do it.</p>
<p><span class="doc-section-title">Parameters:</span></p>
<table><tbody><tr class="doc-section-item"><td><code>value</code></td></tr></tbody></table></div></div>
<div class="doc doc-object doc-function">
<h3 id="pkg.Base.build" class="doc doc-heading"><code class="highlight language-python">build(x: str) -&gt; Base</code>
<span class="doc doc-labels"><small class="doc doc-label doc-label-staticmethod"><code>staticmethod</code></small></span></h3>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-attribute">
<h3 id="pkg.Base.size" class="doc doc-heading"><code class="highlight language-python">size: int</code>
<span class="doc doc-labels"><small class="doc doc-label doc-label-property"><code>property</code></small></span></h3>
<div class="doc doc-contents "></div></div>
</div></div></div>
</div></div>
<div class="doc doc-object doc-module">
<a id="pkg.sub"></a>
<h1 id="pkg.sub_1">pkg.sub</h1>
<div class="doc doc-contents first"><div class="doc doc-children">
<div class="doc doc-object doc-function">
<h2 id="pkg.sub.f" class="doc doc-heading"><code class="highlight language-python">f()</code></h2>
<div class="doc doc-contents "></div></div>
</div></div></div>
</body></html>"##;

    fn param(s: &Symbol, i: usize) -> &Param {
        &s.signature.as_ref().expect("callable").params[i]
    }

    #[test]
    fn html_pages_give_every_module_member_with_its_dotted_path() {
        let s = adapt_html(&[HTML_PAGE]).unwrap();
        assert_eq!(s.package, "pkg");
        assert_eq!(s.source.tool, "mkdocstrings-python (html)");
        for id in [
            "pkg.LIMIT",
            "pkg.pos",
            "pkg.spread",
            "pkg.Base",
            "pkg.Base.method",
            "pkg.Base.build",
            "pkg.Base.size",
            "pkg.sub",
            "pkg.sub.f",
        ] {
            get(&s, id);
        }
        assert_eq!(get(&s, "pkg.LIMIT").kind, Kind::Constant);
        assert_eq!(get(&s, "pkg.LIMIT").ty.as_ref().unwrap().text, "int");
        assert_eq!(get(&s, "pkg.LIMIT").value.as_deref(), Some("5"));
    }

    /// A module page whose functions have a positional-only `/` marker in the last place, in the
    /// middle, and with no marker at all, as mkdocstrings-python prints them.
    const HTML_MARKER_PAGE: &str = r##"<html><body>
<div class="doc doc-object doc-module"><a id="pkg"></a><h1 id="pkg_1">pkg</h1>
<div class="doc doc-contents first"><div class="doc doc-children">
<div class="doc doc-object doc-function">
<h2 id="pkg.last" class="doc doc-heading"><code class="highlight language-python">last(a, /)</code></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.last_default" class="doc doc-heading"><code class="highlight language-python">last_default(a, b=1, /)</code></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.middle" class="doc doc-heading"><code class="highlight language-python">middle(a, /, b)</code></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.none" class="doc doc-heading"><code class="highlight language-python">none(a, b)</code></h2>
<div class="doc doc-contents "></div></div>
</div></div></div></body></html>"##;

    #[test]
    fn html_signature_recovers_a_trailing_positional_only_marker() {
        let s = adapt_html(&[HTML_MARKER_PAGE]).unwrap();
        let last = get(&s, "pkg.last");
        assert_eq!(last.signature.as_ref().unwrap().params.len(), 1);
        assert_eq!(param(last, 0).kind, ParamKind::PositionalOnly);
        let last_default = get(&s, "pkg.last_default");
        assert_eq!(param(last_default, 0).kind, ParamKind::PositionalOnly);
        assert_eq!(param(last_default, 1).kind, ParamKind::PositionalOnly);
        assert_eq!(param(last_default, 1).default.as_deref(), Some("1"));
        let middle = get(&s, "pkg.middle");
        assert_eq!(param(middle, 0).kind, ParamKind::PositionalOnly);
        assert_eq!(param(middle, 1).kind, ParamKind::Positional);
        let none = get(&s, "pkg.none");
        assert_eq!(param(none, 0).kind, ParamKind::Positional);
        assert_eq!(param(none, 1).kind, ParamKind::Positional);
    }

    #[test]
    fn html_signature_gives_kinds_defaults_and_return_type() {
        let s = adapt_html(&[HTML_PAGE]).unwrap();
        let pos = get(&s, "pkg.pos");
        assert_eq!(param(pos, 0).kind, ParamKind::PositionalOnly);
        assert_eq!(param(pos, 0).ty.as_ref().unwrap().text, "int");
        assert_eq!(param(pos, 1).kind, ParamKind::Positional);
        assert_eq!(param(pos, 1).default.as_deref(), Some("None"));
        assert!(param(pos, 1).optional);
        assert_eq!(param(pos, 2).kind, ParamKind::KeywordOnly);
        assert_eq!(param(pos, 2).default.as_deref(), Some("1.5"));
        assert_eq!(
            pos.signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .text,
            "str"
        );
    }

    #[test]
    fn html_signature_gives_variadic_kinds() {
        let s = adapt_html(&[HTML_PAGE]).unwrap();
        let spread = get(&s, "pkg.spread");
        assert_eq!(param(spread, 0).kind, ParamKind::Positional);
        assert_eq!(param(spread, 1).kind, ParamKind::Variadic);
        assert_eq!(param(spread, 1).ty.as_ref().unwrap().text, "int");
        assert_eq!(param(spread, 2).kind, ParamKind::KeywordOnly);
        assert_eq!(param(spread, 2).default.as_deref(), Some("'x'"));
        assert_eq!(param(spread, 3).kind, ParamKind::KeywordVariadic);
    }

    #[test]
    fn html_method_drops_self_and_static_method_keeps_its_parameter() {
        let s = adapt_html(&[HTML_PAGE]).unwrap();
        let method = get(&s, "pkg.Base.method");
        assert_eq!(method.kind, Kind::Method);
        assert_eq!(method.signature.as_ref().unwrap().params.len(), 1);
        assert_eq!(param(method, 0).name, "value");
        let build = get(&s, "pkg.Base.build");
        assert!(build.modifiers.contains(&"static".to_string()));
        assert_eq!(param(build, 0).name, "x");
    }

    #[test]
    fn html_property_is_a_property_typed_by_its_annotation() {
        let s = adapt_html(&[HTML_PAGE]).unwrap();
        let size = get(&s, "pkg.Base.size");
        assert_eq!(size.kind, Kind::Property);
        assert_eq!(size.ty.as_ref().unwrap().text, "int");
    }

    #[test]
    fn html_bases_are_read_as_written_and_inherited_members_come_from_them() {
        let page = r##"<div class="doc doc-object doc-module"><a id="m"></a><h1>m</h1>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-class"><h2 id="m.Base" class="doc doc-heading"><code>Base</code></h2>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-function"><h3 id="m.Base.go" class="doc doc-heading"><code>go(value)</code></h3></div>
</div></div></div>
<div class="doc doc-object doc-class"><h2 id="m.Sub" class="doc doc-heading"><code>Sub</code></h2>
<div class="doc doc-contents"><p class="doc doc-class-bases">Bases: <code><span title="">Base</span></code></p></div></div>
</div></div></div>"##;
        let s = adapt_html(&[page]).unwrap();
        let sub = get(&s, "m.Sub");
        assert_eq!(sub.supertypes[0].ty.text, "Base");
        assert_eq!(get(&s, "m.Sub.go").ext["inherited_from"], "m.Base.go");
    }

    #[test]
    fn html_docstring_is_rendered_text_without_tables_or_titles() {
        let s = adapt_html(&[HTML_PAGE]).unwrap();
        assert_eq!(get(&s, "pkg.Base.method").docs.as_deref(), Some("Do it."));
        assert_eq!(get(&s, "pkg").docs.as_deref(), Some("Module doc."));
    }

    #[test]
    fn html_symbols_list_what_the_page_cannot_give() {
        let s = adapt_html(&[HTML_PAGE]).unwrap();
        assert!(!s.symbols.is_empty());
        for sym in &s.symbols {
            let missing = sym.ext["htmlMissing"].as_array().unwrap();
            assert!(missing.iter().any(|m| m == "decorators"), "{}", sym.id);
            assert!(missing.iter().any(|m| m == "exports"), "{}", sym.id);
        }
    }

    #[test]
    fn html_submodule_page_nests_under_its_package_and_pages_without_modules_are_skipped() {
        let sub_only = r##"<div class="doc doc-object doc-module"><a id="pkg.sub"></a><h1>pkg.sub</h1>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-function"><h2 id="pkg.sub.f" class="doc doc-heading"><code>f()</code></h2></div>
</div></div></div>"##;
        let s = adapt_html(&[sub_only, "<html><body><h1>404</h1></body></html>"]).unwrap();
        assert_eq!(s.package, "pkg");
        assert_eq!(get(&s, "pkg.sub.f").kind, Kind::Function);
        assert_eq!(get(&s, "pkg").kind, Kind::Package);
    }

    #[test]
    fn html_input_without_a_module_page_is_an_error() {
        let e = adapt_html(&["<html><body><h1>404</h1></body></html>"]).unwrap_err();
        assert!(
            e.to_string()
                .contains("no mkdocstrings-python module pages"),
            "{e}"
        );
        assert!(adapt_html(&[]).is_err());
    }

    #[test]
    fn html_input_is_dispatched_for_python_and_json_is_unchanged() {
        use crate::adapters::{InputFormat, adapt_with};
        let s = adapt_with("python", InputFormat::Html, &[HTML_PAGE]).unwrap();
        assert_eq!(s.source.tool, "mkdocstrings-python (html)");
        assert_eq!(snap().source.tool, "griffe");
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
        assert_eq!(s.package, "zitadel_client");
        assert_eq!(s.language, "python");
        assert_eq!(s.source.tool, "griffe");
        let count = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
        assert_eq!(s.symbols.len(), 54);
        assert_eq!(count(Kind::Package), 7);
        assert_eq!(count(Kind::Class), 4);
        assert_eq!(count(Kind::Protocol), 1);
        assert_eq!(count(Kind::Other), 23);
        assert_eq!(s.unresolved.len(), 3);
        let ids: Vec<&String> = s.symbols.iter().map(|x| &x.id).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
        assert_eq!(s, snap());
    }

    #[test]
    fn dataclass_init_is_fully_mapped() {
        let s = snap();
        let c = get(&s, "zitadel_client.configuration.Configuration.__init__");
        assert_eq!(c.kind, Kind::Constructor);
        let sig = c.signature.as_ref().unwrap();
        assert_eq!(sig.params.len(), 2);
        let p = &sig.params[0];
        assert_eq!(p.name, "base_url");
        assert_eq!(p.kind, ParamKind::Positional);
        assert!(p.optional);
        assert_eq!(p.default.as_deref(), Some("'https://zitadel.com'"));
        let t = p.ty.as_ref().unwrap();
        assert_eq!((t.text.as_str(), t.origin), ("str", Origin::Builtin));
        let h = sig.params[1].ty.as_ref().unwrap();
        assert_eq!(h.text, "Mapping[str, str]");
        assert_eq!(h.origin, Origin::Builtin);
        assert_eq!(h.args.len(), 2);
        assert_eq!(h.args[0].text, "str");
        assert_eq!(sig.returns.as_ref().unwrap().text, "None");
    }

    #[test]
    fn abstract_and_classmethod_modifiers() {
        let s = snap();
        let m = get(
            &s,
            "zitadel_client.auth.authenticator.Authenticator.get_host",
        );
        assert_eq!(m.kind, Kind::Method);
        assert_eq!(m.modifiers, vec!["abstract"]);
        assert_eq!(
            m.parent.as_deref(),
            Some("zitadel_client.auth.authenticator.Authenticator")
        );
        let cm = get(&s, "zitadel_client.configuration.Configuration.builder");
        assert_eq!(cm.modifiers, vec!["classmethod"]);
        // `cls` is not part of the call signature
        assert!(
            cm.signature
                .as_ref()
                .unwrap()
                .params
                .iter()
                .all(|p| p.name != "cls")
        );
    }

    #[test]
    fn visibility_from_exports_and_underscores() {
        let s = snap();
        assert_eq!(
            get(&s, "zitadel_client.auth.authenticator.Authenticator").visibility,
            Visibility::Public
        );
        let priv_attr = get(
            &s,
            "zitadel_client.configuration.ConfigurationBuilder._base_url",
        );
        assert_eq!(priv_attr.visibility, Visibility::Private);
        assert!(priv_attr.internal);
        // exported re-export alias is public, chained to the canonical target
        let a = get(&s, "zitadel_client.auth.Authenticator");
        assert_eq!(a.kind, Kind::Class);
        assert_eq!(a.visibility, Visibility::Public);
        assert_eq!(
            a.ext["alias_of"],
            Value::from("zitadel_client.auth.authenticator.Authenticator")
        );
        // an imported helper that is not exported is private
        assert_eq!(
            get(&s, "zitadel_client.configuration.Mapping").visibility,
            Visibility::Private
        );
        assert!(!s.symbols.iter().any(|x| x.name == "__all__"));
    }

    #[test]
    fn attribute_value_type_and_kind() {
        let s = snap();
        let f = get(&s, "zitadel_client.configuration.Configuration.base_url");
        assert_eq!(f.kind, Kind::Field);
        assert_eq!(f.value.as_deref(), Some("'https://zitadel.com'"));
        assert!(f.docs.as_deref().unwrap().starts_with("The base URL"));
        let d = get(
            &s,
            "zitadel_client.configuration.Configuration.default_headers",
        );
        assert!(
            d.value
                .as_deref()
                .unwrap()
                .starts_with("field(default_factory=lambda: MappingProxyType(")
        );
    }

    #[test]
    fn class_supertypes_and_annotations() {
        let s = snap();
        let c = get(&s, "zitadel_client.api_client.ApiClient");
        assert_eq!(c.kind, Kind::Protocol);
        assert_eq!(c.supertypes[0].relation, "extends");
        assert_eq!(c.supertypes[0].ty.text, "Protocol");
        assert_eq!(c.annotations, vec!["runtime_checkable"]);
        let d = get(&s, "zitadel_client.configuration.Configuration");
        assert!(d.modifiers.contains(&"dataclass".to_string()));
    }

    fn mini(extra_member: &str) -> String {
        format!(
            r#"{{"pkg":{{"kind":"module","name":"pkg","exports":null,"imports":{{"deprecated":"warnings.deprecated"}},"members":{{{extra_member}}}}}}}"#
        )
    }

    #[test]
    fn deprecated_decorator_and_inheritance() {
        let json = mini(
            r#""Base":{"kind":"class","name":"Base","bases":[],"decorators":[],"members":{
                "run":{"kind":"function","name":"run","parameters":[{"name":"self","kind":"positional or keyword","annotation":null,"default":null},
                  {"name":"x","kind":"keyword-only","annotation":{"cls":"ExprBinOp","left":{"cls":"ExprName","name":"int"},"operator":"|","right":{"cls":"ExprName","name":"None"}},"default":"None"},
                  {"name":"args","kind":"variadic positional","annotation":null,"default":null}],
                  "returns":null,"labels":["async"],
                  "decorators":[{"value":{"cls":"ExprCall","function":{"cls":"ExprName","name":"deprecated"},"arguments":["'use go'"]}}]}}},
               "Child":{"kind":"class","name":"Child","bases":[{"cls":"ExprName","name":"Base"}],"decorators":[],"members":{}}"#,
        );
        let s = adapt(&json).unwrap();
        let run = get(&s, "pkg.Base.run");
        assert_eq!(
            run.deprecated.as_ref().unwrap().message.as_deref(),
            Some("use go")
        );
        assert_eq!(run.modifiers, vec!["async"]);
        let sig = run.signature.as_ref().unwrap();
        assert_eq!(sig.params[0].kind, ParamKind::KeywordOnly);
        assert_eq!(sig.params[0].ty.as_ref().unwrap().nullable, Some(true));
        assert_eq!(sig.params[0].ty.as_ref().unwrap().args.len(), 2);
        assert_eq!(sig.params[1].kind, ParamKind::Variadic);
        assert!(sig.params[1].optional);
        let inh = get(&s, "pkg.Child.run");
        assert_eq!(inh.ext["inherited_from"], Value::from("pkg.Base.run"));
        assert_eq!(inh.visibility, Visibility::Public);
        assert_eq!(
            get(&s, "pkg.Child").supertypes[0].ty.origin,
            Origin::Internal
        );
    }

    fn origins(t: &TypeRef, out: &mut Vec<Origin>) {
        out.push(t.origin);
        for a in &t.args {
            origins(a, out);
        }
    }

    #[test]
    fn sample_has_no_external_types_from_own_package() {
        let s = snap();
        let mut seen = Vec::new();
        for sym in &s.symbols {
            let refs = sym
                .ty
                .iter()
                .chain(sym.supertypes.iter().map(|x| &x.ty))
                .chain(
                    sym.signature
                        .iter()
                        .flat_map(|sig| sig.params.iter().filter_map(|p| p.ty.as_ref())),
                )
                .chain(sym.signature.iter().filter_map(|sig| sig.returns.as_ref()));
            for t in refs {
                origins(t, &mut seen);
            }
        }
        assert!(seen.contains(&Origin::Internal));
        assert!(!seen.contains(&Origin::External));
    }

    #[test]
    fn type_variables_in_scope_are_type_params() {
        let json = r#"{"pkg":{"kind":"module","name":"pkg","exports":null,"imports":{},"members":{
            "T":{"kind":"attribute","name":"T","annotation":null,
                 "value":{"cls":"ExprCall","function":{"cls":"ExprName","name":"TypeVar"},"arguments":["'T'"]}},
            "ident":{"kind":"function","name":"ident","returns":{"cls":"ExprSubscript",
                 "left":{"cls":"ExprName","name":"list"},"slice":{"cls":"ExprName","name":"T"}},
                 "parameters":[{"name":"x","kind":"positional or keyword","default":null,
                 "annotation":{"cls":"ExprName","name":"T"}}],"decorators":[]},
            "Box":{"kind":"class","name":"Box","bases":[],"decorators":[],
                 "type_parameters":[{"name":"U","kind":"type-parameter","bound":null,"constraints":null,"default":null}],
                 "members":{"get":{"kind":"function","name":"get","decorators":[],
                 "parameters":[{"name":"self","kind":"positional or keyword","default":null,"annotation":null}],
                 "returns":{"cls":"ExprName","name":"U"}}}}}}}"#;
        let s = adapt(json).unwrap();
        let ident = get(&s, "pkg.ident").signature.as_ref().unwrap();
        let x = ident.params[0].ty.as_ref().unwrap();
        assert_eq!((x.origin, x.target.as_deref()), (Origin::TypeParam, None));
        let ret = ident.returns.as_ref().unwrap();
        assert_eq!(ret.args[0].text, "T");
        assert_eq!(
            (ret.args[0].origin, ret.args[0].target.clone()),
            (Origin::TypeParam, None)
        );
        assert_eq!(ret.origin, Origin::Builtin);
        assert_eq!(get(&s, "pkg.Box").type_params[0].name, "U");
        let get_ret = get(&s, "pkg.Box.get")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap();
        assert_eq!(
            (get_ret.origin, get_ret.target.as_deref()),
            (Origin::TypeParam, None)
        );
    }

    #[test]
    fn own_package_types_missing_from_dump_are_internal() {
        let json = r#"{"pkg":{"kind":"module","name":"pkg","exports":null,
            "imports":{"Gone":"pkg.gone.Gone"},"members":{
            "Here":{"kind":"class","name":"Here","bases":[],"decorators":[],"members":{}},
            "Alias":{"kind":"alias","name":"Alias","target_path":"pkg.lost.Lost"},
            "make":{"kind":"function","name":"make","returns":null,"decorators":[],"parameters":[
                {"name":"a","kind":"positional or keyword","default":null,"annotation":{"cls":"ExprName","name":"Gone"}},
                {"name":"b","kind":"positional or keyword","default":null,"annotation":"pkg.lost.Lost"},
                {"name":"c","kind":"positional or keyword","default":null,"annotation":{"cls":"ExprName","name":"Here"}}]}}}}"#;
        let s = adapt(json).unwrap();
        let params = &get(&s, "pkg.make").signature.as_ref().unwrap().params;
        for p in &params[..2] {
            let t = p.ty.as_ref().unwrap();
            assert_eq!(
                (t.origin, t.target.as_deref()),
                (Origin::Internal, None),
                "{}",
                t.text
            );
        }
        let here = params[2].ty.as_ref().unwrap();
        assert_eq!(
            (here.origin, here.target.as_deref()),
            (Origin::Internal, Some("pkg.Here"))
        );
        assert_eq!(
            get(&s, "pkg.Alias").ext["target_origin"],
            Value::from("internal")
        );
    }

    #[test]
    fn foreign_and_stdlib_types_keep_their_origin() {
        let json = r#"{"pkg":{"kind":"module","name":"pkg","exports":null,
            "imports":{"Session":"requests.sessions.Session","Mapping":"typing.Mapping"},"members":{
            "make":{"kind":"function","name":"make","returns":null,"decorators":[],"parameters":[
                {"name":"a","kind":"positional or keyword","default":null,"annotation":{"cls":"ExprName","name":"Session"}},
                {"name":"b","kind":"positional or keyword","default":null,"annotation":{"cls":"ExprName","name":"Mapping"}},
                {"name":"c","kind":"positional or keyword","default":null,"annotation":"os.PathLike"}]}}}}"#;
        let s = adapt(json).unwrap();
        let params = &get(&s, "pkg.make").signature.as_ref().unwrap().params;
        let origin = |i: usize| params[i].ty.as_ref().unwrap().origin;
        assert_eq!(origin(0), Origin::External);
        assert_eq!(origin(1), Origin::Builtin);
        assert_eq!(origin(2), Origin::Builtin);
    }

    #[test]
    fn raw_fields_are_kept_in_ext() {
        let s = snap();
        let m = s
            .symbols
            .iter()
            .find(|s| s.ext.contains_key("lineno"))
            .unwrap();
        assert!(m.ext.contains_key("endlineno"));
        assert!(m.ext.contains_key("analysis") || m.ext.contains_key("kind"));
    }

    #[test]
    fn rejects_malformed_input() {
        assert!(adapt("not json").is_err());
        assert!(adapt("[]").is_err());
        assert!(adapt("{}").is_err());
        assert!(adapt(r#"{"p": 3}"#).is_err());
    }

    const LEAK: &str = include_str!("../../../languages/python/fixtures/samples/leakdemo.json");

    #[test]
    fn leak_demo_private_type_is_private() {
        let s = adapt(LEAK).unwrap();
        assert_eq!(s.package, "demo_lib");
        assert_eq!(
            get(&s, "demo_lib._impl._Internals").visibility,
            Visibility::Private
        );
        assert_eq!(
            get(&s, "demo_lib.client.Client").visibility,
            Visibility::Public
        );
    }

    #[test]
    fn leak_demo_private_type_is_returned_by_public_method() {
        let s = adapt(LEAK).unwrap();
        let peek = get(&s, "demo_lib.client.Client.peek");
        assert_eq!(peek.visibility, Visibility::Public);
        let ret = peek
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .expect("return type");
        assert_eq!(ret.text, "_Internals");
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target.as_deref(), Some("demo_lib._impl._Internals"));
        assert_eq!(
            get(&s, "demo_lib._impl._Internals").visibility,
            Visibility::Private
        );
    }

    #[test]
    fn leak_demo_dependency_type_is_external() {
        let s = adapt(LEAK).unwrap();
        let headers = get(&s, "demo_lib.client.Headers");
        assert_eq!(headers.ext["alias_of"], "dep.Headers");
        assert_eq!(headers.ext["target_origin"], "external");
        let ret = get(&s, "demo_lib.client.Client.headers")
            .signature
            .clone()
            .unwrap()
            .returns
            .unwrap();
        assert_eq!(ret.text, "Headers");
        assert_eq!(ret.origin, Origin::External);
        assert!(s.symbols.iter().all(|x| x.id != "dep.Headers"));
    }

    #[test]
    fn leak_demo_protocol_is_exposed_by_init() {
        let s = adapt(LEAK).unwrap();
        assert_eq!(get(&s, "demo_lib.client.Transport").kind, Kind::Protocol);
        let init = get(&s, "demo_lib.client.Client.__init__");
        let param = &init.signature.as_ref().unwrap().params[0];
        assert_eq!(param.name, "t");
        let ty = param.ty.as_ref().expect("parameter type");
        assert_eq!(ty.text, "Transport");
        assert_eq!(ty.origin, Origin::Internal);
        assert_eq!(ty.target.as_deref(), Some("demo_lib.client.Transport"));
    }
}
