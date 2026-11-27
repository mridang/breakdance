//! Go adapter: converts Go documentation into a [`Snapshot`]. The default input is pkgsite HTML
//! (one pkg.go.dev-shaped page per package, see [`adapt_html`]); the `languages/go/code/extractor` JSON dump
//! (go/packages + go/types + go/doc) is still read by [`adapt`] for comparison runs only.
//!
//! Decisions:
//! - Ids are built from names only: package `import/path`, top-level `import/path.Name`,
//!   members `import/path.Type.Member` (methods, interface methods, fields). Promoted methods
//!   are owned by the embedding type (`ext.promoted = true`, `ext.receiver` keeps the original).
//! - Visibility comes from the emitter's per-symbol `visibility` field: `private` (unexported)
//!   -> Private, `internal` (in an `internal/` package) -> Internal, otherwise (or absent, as in
//!   exported-only dumps) Public. Each package is a
//!   `Package` symbol (`ext`: goos/goarch/tags); top-level symbols have it as parent.
//! - Kinds: struct -> Struct, interface -> Interface, alias and defined types -> TypeAlias
//!   (`modifiers`: `alias` or `defined`; `ty` = aliased/underlying type), func -> Function,
//!   method (concrete or interface) -> Method, const -> Constant, var -> Variable,
//!   struct field -> Field (`ext.tag`, `ext.embedded`).
//! - Embedded structs/interfaces become `supertypes` with relation `embeds`.
//! - Pointer receivers: modifier `pointer-receiver` plus `ext.ptrRecv`.
//! - Results: no result -> `returns = None`; one -> that type; several -> a tuple `TypeRef`
//!   with text `(A, B)` whose `args` are the members. `ext.results` always holds the list of
//!   `{name?, type}` for functions with results (named results are visible there).
//! - Variadic: the last param has `ParamKind::Variadic` and the element type (`[]T` -> `T`).
//! - Type parameters: `bounds` is the constraint split on top-level `|` (`~int | ~string`).
//! - Module path: the `module` field, or when empty the longest common import-path prefix of
//!   all packages (cut to host/owner/repo[/vN] for dotted hosts). It decides `Origin::Internal`.
//!   Origin: a type parameter in scope (the declaration's own, or a method receiver's, names)
//!   = TypeParam; predeclared names, `~T` terms and `untyped X` = Builtin; a path under the
//!   own module = Internal, with `target` only when the dump declares that type (otherwise the
//!   target is left empty); first path element with a dot = External; other stdlib paths =
//!   Builtin. Structural heads with no named type (`func(...)`, tuples `(A, B)`) stay Unknown:
//!   their members carry the origins in `args`, or the text in the case of `func` literals.
//! - `deprecated` comes from the emitter field, or a `Deprecated:` doc paragraph as fallback.
//! - Output is sorted by id.
//!
//! HTML input ([`adapt_html`]): one pkg.go.dev-shaped package page per package. The page is
//! turned into the same dump the JSON path reads, so the rules above apply unchanged.
//! - Package path: `[data-test-id="UnitHeader-importPath"]`, else the `<title>`
//!   (`name package - path - Go Packages`). Overview: `.Documentation-overview p`.
//! - Declarations: `h3`/`h4` headings with `data-kind` (`function`, `method`, `type`) and an `id`
//!   (`Client`, `Client.Fetch`); the first following `<pre>` is the declaration, the following
//!   `<p>` are the doc. `.Documentation-constants` / `.Documentation-variables` `<pre>` blocks
//!   hold the values. Kinds, parameters, results, fields and interface methods are parsed from
//!   the declaration text.
//! - Types are qualified from the links in the declaration (`/example.com/dep#Headers`, or
//!   `#Response` for the page's own package); an unlinked non-predeclared name belongs to the
//!   page's package, so an unexported type named by an exported signature is `Internal` with no
//!   target, since pkg.go.dev never lists it.
//! - Real input: the pages are `pkgsite` output (golang.org/x/pkgsite v0.7.0 serving the local
//!   modules), not hand-written. It has no `UnitHeader-importPath` element (the path comes from
//!   `<title>`), writes `pkg.Name` as two links, versions links (`/example.com/lib@v0.0.0/...`),
//!   and still lists exported methods that return unexported types (`Peek`), which the page
//!   shows with the bare name `*state`. Unexported types themselves are never listed.
//! - Limits: only the exported API is shown, so every symbol is `Public` (`Internal` inside an
//!   `internal/` package) and unexported types, fields and methods are absent; struct fields
//!   and interface methods come from the declaration only (no per-field docs); parameter names
//!   inside `func(...)` types are not told apart from type names; `iota` constants keep their
//!   source text only; the module path is inferred from the page paths.

use crate::model::*;
use anyhow::Context;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[derive(Deserialize)]
struct Dump {
    #[serde(default)]
    module: String,
    #[serde(default)]
    goos: String,
    #[serde(default)]
    goarch: String,
    #[serde(default)]
    tags: String,
    packages: Vec<Pkg>,
}

#[derive(Deserialize)]
struct Pkg {
    #[serde(rename = "importPath")]
    import_path: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    doc: String,
    #[serde(default)]
    visibility: String,
    #[serde(default)]
    types: Vec<Ty>,
    #[serde(default)]
    funcs: Vec<Func>,
    #[serde(default)]
    values: Vec<Val>,
}

#[derive(Deserialize, Default)]
struct P {
    #[serde(default)]
    name: String,
    #[serde(rename = "type", default)]
    ty: String,
}

#[derive(Deserialize, Default)]
struct Sig {
    #[serde(rename = "typeParams", default)]
    type_params: Vec<P>,
    #[serde(default)]
    params: Vec<P>,
    #[serde(default)]
    results: Vec<P>,
    #[serde(default)]
    variadic: bool,
}

#[derive(Deserialize)]
struct Func {
    name: String,
    #[serde(default)]
    recv: String,
    #[serde(rename = "ptrRecv", default)]
    ptr_recv: bool,
    #[serde(default)]
    sig: Sig,
    #[serde(default)]
    deprecated: String,
    #[serde(default)]
    doc: String,
    #[serde(default)]
    visibility: String,
}

#[derive(Deserialize)]
struct Field {
    name: String,
    #[serde(rename = "type", default)]
    ty: String,
    #[serde(default)]
    tag: String,
    #[serde(default)]
    embedded: bool,
    #[serde(default)]
    visibility: String,
}

#[derive(Deserialize)]
struct Ty {
    name: String,
    kind: String,
    #[serde(rename = "typeParams", default)]
    type_params: Vec<P>,
    #[serde(default)]
    underlying: String,
    #[serde(rename = "aliasOf", default)]
    alias_of: String,
    #[serde(default)]
    fields: Vec<Field>,
    #[serde(default)]
    embeds: Vec<String>,
    #[serde(rename = "interfaceMethods", default)]
    interface_methods: Vec<Func>,
    #[serde(default)]
    methods: Vec<Func>,
    #[serde(default)]
    deprecated: String,
    #[serde(default)]
    doc: String,
    #[serde(default)]
    visibility: String,
}

#[derive(Deserialize)]
struct Val {
    name: String,
    #[serde(default)]
    kind: String,
    #[serde(rename = "type", default)]
    ty: String,
    #[serde(default)]
    value: String,
    #[serde(default)]
    deprecated: String,
    #[serde(default)]
    doc: String,
    #[serde(default)]
    visibility: String,
}

const PREDECLARED: &[&str] = &[
    "bool",
    "byte",
    "comparable",
    "complex64",
    "complex128",
    "error",
    "float32",
    "float64",
    "int",
    "int8",
    "int16",
    "int32",
    "int64",
    "rune",
    "string",
    "uint",
    "uint8",
    "uint16",
    "uint32",
    "uint64",
    "uintptr",
    "any",
    "nil",
];

/// Convert the raw go tool output into a [`Snapshot`].
pub fn adapt(input: &str) -> anyhow::Result<Snapshot> {
    let dump: Dump = serde_json::from_str(input).context("invalid go extractor JSON")?;
    adapt_dump(
        dump,
        "go/packages+go/types+go/doc (extractors/go)",
        Vec::new(),
    )
}

/// Convert godoc HTML pages (one package page each, pkg.go.dev layout) into a [`Snapshot`].
pub fn adapt_html(pages: &[&str]) -> anyhow::Result<Snapshot> {
    anyhow::ensure!(!pages.is_empty(), "no go HTML pages given");
    let mut packages = Vec::new();
    let mut unresolved = Vec::new();
    for page in pages {
        let (pkg, warnings) = html::parse_page(page)?;
        unresolved.extend(warnings.into_iter().map(|reason| Unresolved {
            symbol: Some(pkg.import_path.clone()),
            reason,
        }));
        packages.push(pkg);
    }
    let dump = Dump {
        module: String::new(),
        goos: String::new(),
        goarch: String::new(),
        tags: String::new(),
        packages,
    };
    adapt_dump(dump, "godoc-html (pkg.go.dev layout)", unresolved)
}

fn adapt_dump(dump: Dump, tool: &str, mut unresolved: Vec<Unresolved>) -> anyhow::Result<Snapshot> {
    let paths: Vec<&str> = dump
        .packages
        .iter()
        .map(|p| p.import_path.as_str())
        .collect();
    let module = if dump.module.is_empty() {
        let m = infer_module(&paths);
        if !m.is_empty() {
            unresolved.push(Unresolved {
                symbol: None,
                reason: format!("module path not in input; inferred `{m}` from import paths"),
            });
        }
        m
    } else {
        dump.module.clone()
    };
    let known: BTreeSet<String> = dump
        .packages
        .iter()
        .flat_map(|p| {
            p.types
                .iter()
                .map(move |t| format!("{}.{}", p.import_path, t.name))
        })
        .collect();
    let cx = Cx {
        module: &module,
        known: &known,
        tparams: vec![],
    };
    let mut syms = Vec::new();
    for p in &dump.packages {
        adapt_pkg(&cx, &dump, p, &mut syms, &mut unresolved);
    }
    syms.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "go".into(),
        package: module,
        source: SourceInfo {
            tool: tool.into(),
            tool_version: None,
            format_version: None,
        },
        symbols: syms,
        unresolved,
    })
}

struct Cx<'a> {
    /// Inferred or declared own module path; decides `Origin::Internal`.
    module: &'a str,
    /// `id`s of every type declared in the dump; only these get a `target`.
    known: &'a BTreeSet<String>,
    /// Type parameter names in scope at the declaration being converted.
    tparams: Vec<String>,
}

impl Cx<'_> {
    /// The same context with `names` as the type parameters in scope.
    fn with_tparams(&self, names: Vec<String>) -> Cx<'_> {
        Cx {
            module: self.module,
            known: self.known,
            tparams: names,
        }
    }
}

fn tparam_names(ps: &[P]) -> Vec<String> {
    ps.iter().map(|p| p.name.clone()).collect()
}

/// Names bound by a receiver's type arguments: `*Foo[K, V]` gives `K` and `V`. Interface
/// methods spell the receiver with constraints, `Foo[K Constraint]`, so only the first word of
/// each argument is the name.
fn recv_tparams(recv: &str) -> Option<Vec<String>> {
    let open = recv.find('[')?;
    let close = matching_bracket(&recv[open..])?;
    let names = split_top(&recv[open + 1..open + close], ',')
        .iter()
        .filter_map(|a| a.split_whitespace().next().map(String::from))
        .collect();
    Some(names)
}

fn infer_module(paths: &[&str]) -> String {
    let Some(first) = paths.first() else {
        return String::new();
    };
    let mut common: Vec<&str> = first.split('/').collect();
    for p in &paths[1..] {
        let segs: Vec<&str> = p.split('/').collect();
        let n = common.iter().zip(&segs).take_while(|(a, b)| a == b).count();
        common.truncate(n);
    }
    if common.first().is_some_and(|h| h.contains('.')) && common.len() > 3 {
        let mut n = 3;
        let is_ver = |s: &str| {
            s.len() > 1 && s.starts_with('v') && s[1..].bytes().all(|b| b.is_ascii_digit())
        };
        if is_ver(common[3]) {
            n = 4;
        }
        common.truncate(n);
    }
    common.join("/")
}

fn adapt_pkg(cx: &Cx, d: &Dump, p: &Pkg, out: &mut Vec<Symbol>, unres: &mut Vec<Unresolved>) {
    let pid = p.import_path.clone();
    let mut ps = base(&pid, Kind::Package, &p.name, None, &p.doc, "");
    ps.ext.insert("goos".into(), json!(d.goos));
    ps.ext.insert("goarch".into(), json!(d.goarch));
    ps.ext.insert("tags".into(), json!(d.tags));
    ps.visibility = vis(&p.visibility);
    keep(&mut ps, "visibility", &p.visibility);
    out.push(ps);

    for t in &p.types {
        let tid = format!("{pid}.{}", t.name);
        let kind = match t.kind.as_str() {
            "struct" => Kind::Struct,
            "interface" => Kind::Interface,
            "alias" | "defined" => Kind::TypeAlias,
            other => {
                unres.push(Unresolved {
                    symbol: Some(tid.clone()),
                    reason: format!("unknown type kind `{other}`"),
                });
                Kind::Other
            }
        };
        let mut s = base(&tid, kind, &t.name, Some(&pid), &t.doc, &t.deprecated);
        s.visibility = vis(&t.visibility);
        keep(&mut s, "kind", &t.kind);
        keep(&mut s, "visibility", &t.visibility);
        let tcx = cx.with_tparams(tparam_names(&t.type_params));
        s.type_params = type_params(&tcx, &t.type_params);
        match t.kind.as_str() {
            "alias" => {
                s.modifiers.push("alias".into());
                s.ty = Some(type_ref(&tcx, &t.alias_of));
            }
            "defined" => {
                s.modifiers.push("defined".into());
                s.ty = Some(type_ref(&tcx, &t.underlying));
            }
            _ => {}
        }
        for e in &t.embeds {
            s.supertypes.push(Supertype {
                relation: "embeds".into(),
                ty: type_ref(&tcx, e),
            });
        }
        for f in &t.fields {
            if f.embedded {
                s.supertypes.push(Supertype {
                    relation: "embeds".into(),
                    ty: type_ref(&tcx, &f.ty),
                });
            }
        }
        out.push(s);

        for f in &t.fields {
            let mut fs = base(
                &format!("{tid}.{}", f.name),
                Kind::Field,
                &f.name,
                Some(&tid),
                "",
                "",
            );
            fs.visibility = vis(&f.visibility);
            keep(&mut fs, "visibility", &f.visibility);
            fs.ty = Some(type_ref(&tcx, &f.ty));
            if !f.tag.is_empty() {
                fs.ext.insert("tag".into(), json!(f.tag));
            }
            if f.embedded {
                fs.ext.insert("embedded".into(), json!(true));
            }
            out.push(fs);
        }
        let owner_tparams = tparam_names(&t.type_params);
        for m in &t.interface_methods {
            let mut ms = method(cx, &tid, m, false, &owner_tparams);
            ms.ext.insert("interfaceMethod".into(), json!(true));
            out.push(ms);
        }
        for m in &t.methods {
            let mut ms = method(cx, &tid, m, true, &owner_tparams);
            if strip_recv(&m.recv) != tid {
                ms.ext.insert("promoted".into(), json!(true));
            }
            out.push(ms);
        }
    }
    for f in &p.funcs {
        let id = format!("{pid}.{}", f.name);
        let mut s = base(
            &id,
            Kind::Function,
            &f.name,
            Some(&pid),
            &f.doc,
            &f.deprecated,
        );
        s.visibility = vis(&f.visibility);
        keep(&mut s, "visibility", &f.visibility);
        let fcx = cx.with_tparams(tparam_names(&f.sig.type_params));
        s.type_params = type_params(&fcx, &f.sig.type_params);
        fill_sig(&fcx, &mut s, &f.sig);
        out.push(s);
    }
    for v in &p.values {
        let id = format!("{pid}.{}", v.name);
        let kind = match v.kind.as_str() {
            "const" => Kind::Constant,
            "var" => Kind::Variable,
            other => {
                unres.push(Unresolved {
                    symbol: Some(id.clone()),
                    reason: format!("unknown value kind `{other}`"),
                });
                Kind::Variable
            }
        };
        let mut s = base(&id, kind, &v.name, Some(&pid), &v.doc, &v.deprecated);
        s.visibility = vis(&v.visibility);
        keep(&mut s, "kind", &v.kind);
        keep(&mut s, "visibility", &v.visibility);
        s.ty = Some(type_ref(cx, &v.ty));
        if !v.value.is_empty() {
            s.value = Some(v.value.clone());
        }
        out.push(s);
    }
}

/// Stores the original string of an input field under its own name in `ext` (additive only).
fn keep(s: &mut Symbol, key: &str, v: &str) {
    if !v.is_empty() {
        s.ext.entry(key.to_string()).or_insert_with(|| json!(v));
    }
}

fn method(cx: &Cx, owner: &str, m: &Func, concrete: bool, owner_tparams: &[String]) -> Symbol {
    let mut s = base(
        &format!("{owner}.{}", m.name),
        Kind::Method,
        &m.name,
        Some(owner),
        &m.doc,
        &m.deprecated,
    );
    s.visibility = vis(&m.visibility);
    keep(&mut s, "visibility", &m.visibility);
    keep(&mut s, "recv", &m.recv);
    if concrete {
        s.ext.insert("receiver".into(), json!(m.recv));
        if m.ptr_recv {
            s.modifiers.push("pointer-receiver".into());
            s.ext.insert("ptrRecv".into(), json!(true));
        }
    }
    // The receiver names its type parameters itself (`func (c Foo[K]) ...`), so those names
    // win; interface methods have no receiver and use the owner's declared names.
    let names = recv_tparams(&m.recv).unwrap_or_else(|| owner_tparams.to_vec());
    fill_sig(&cx.with_tparams(names), &mut s, &m.sig);
    s
}

fn fill_sig(cx: &Cx, s: &mut Symbol, sig: &Sig) {
    let n = sig.params.len();
    if sig.variadic {
        s.ext.insert("variadic".into(), json!(true));
        if let Some(last) = sig.params.last() {
            s.ext.insert("variadicParamType".into(), json!(last.ty));
        }
    }
    let params = sig
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let variadic = sig.variadic && i + 1 == n;
            let text = if variadic {
                p.ty.strip_prefix("[]").unwrap_or(&p.ty)
            } else {
                &p.ty
            };
            Param {
                name: if p.name.is_empty() {
                    "_".into()
                } else {
                    p.name.clone()
                },
                kind: if variadic {
                    ParamKind::Variadic
                } else {
                    ParamKind::Positional
                },
                ty: Some(type_ref(cx, text)),
                optional: variadic,
                default: None,
            }
        })
        .collect();
    let returns = match sig.results.len() {
        0 => None,
        1 => Some(type_ref(cx, &sig.results[0].ty)),
        _ => {
            let args: Vec<TypeRef> = sig.results.iter().map(|r| type_ref(cx, &r.ty)).collect();
            let text = format!(
                "({})",
                sig.results
                    .iter()
                    .map(|r| r.ty.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            Some(TypeRef {
                text,
                origin: Origin::Unknown,
                target: None,
                args,
                nullable: None,
            })
        }
    };
    if !sig.results.is_empty() {
        let rs: Vec<Value> = sig
            .results
            .iter()
            .map(|r| {
                if r.name.is_empty() {
                    json!({"type": r.ty})
                } else {
                    json!({"name": r.name, "type": r.ty})
                }
            })
            .collect();
        s.ext.insert("results".into(), Value::Array(rs));
    }
    s.signature = Some(Signature {
        params,
        returns,
        throws: vec![],
    });
}

/// Maps the emitter's per-symbol `visibility` (`public|internal|private`); absent means a dump
/// from the exported-only emitter, where everything is public.
fn vis(v: &str) -> Visibility {
    match v {
        "private" => Visibility::Private,
        "internal" => Visibility::Internal,
        _ => Visibility::Public,
    }
}

fn base(id: &str, kind: Kind, name: &str, parent: Option<&str>, doc: &str, dep: &str) -> Symbol {
    let mut s = Symbol::new(id, kind, name);
    s.parent = parent.map(String::from);
    s.visibility = Visibility::Public;
    if !doc.trim().is_empty() {
        s.docs = Some(doc.trim_end().to_string());
    }
    let msg = if dep.is_empty() {
        deprecated_from_doc(doc)
    } else {
        Some(dep.to_string())
    };
    if let Some(m) = msg {
        s.deprecated = Some(Deprecation {
            message: if m.is_empty() { None } else { Some(m) },
            since: None,
            for_removal: false,
        });
    }
    s
}

fn deprecated_from_doc(doc: &str) -> Option<String> {
    doc.split("\n\n")
        .map(str::trim)
        .find_map(|p| p.strip_prefix("Deprecated:").map(|r| r.trim().to_string()))
}

fn type_params(cx: &Cx, ps: &[P]) -> Vec<TypeParam> {
    ps.iter()
        .map(|p| TypeParam {
            name: p.name.clone(),
            bounds: split_top(&p.ty, '|')
                .into_iter()
                .map(|b| type_ref(cx, &b))
                .collect(),
            variance: None,
            default: None,
        })
        .collect()
}

fn strip_recv(recv: &str) -> String {
    let r = recv.trim_start_matches('*');
    match r.find('[') {
        Some(i) => r[..i].to_string(),
        None => r.to_string(),
    }
}

/// Split at top-level occurrences of `sep` (outside brackets/parens/braces).
fn split_top(s: &str, sep: char) -> Vec<String> {
    let (mut depth, mut cur, mut out) = (0i32, String::new(), Vec::new());
    for c in s.chars() {
        match c {
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    out.push(cur.trim().to_string());
    out.retain(|x| !x.is_empty());
    out
}

fn matching_bracket(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => {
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

fn type_ref(cx: &Cx, text: &str) -> TypeRef {
    let text = text.trim();
    let mut t = TypeRef::text(text);
    if text.starts_with('*') {
        t.nullable = Some(true);
    }
    if let Some(rest) = text.strip_prefix("untyped ") {
        if !rest.is_empty() {
            t.origin = Origin::Builtin;
        }
        return t;
    }
    // Strip type constructors down to the element/head named type.
    let mut h = text;
    loop {
        if let Some(r) = h.strip_prefix('*') {
            h = r;
        } else if let Some(r) = h.strip_prefix("<-chan ") {
            h = r;
        } else if let Some(r) = h.strip_prefix("chan<- ") {
            h = r;
        } else if let Some(r) = h.strip_prefix("chan ") {
            h = r;
        } else if let Some(r) = h.strip_prefix("...") {
            h = r;
        } else if let Some(r) = h.strip_prefix('~') {
            // Type-set terms in constraints: `~int`.
            h = r;
        } else if h.starts_with("map[") {
            match matching_bracket(&h[3..]) {
                Some(i) => h = &h[3 + i + 1..],
                None => return t,
            }
        } else if h.starts_with('[') {
            match matching_bracket(h) {
                Some(i) => h = &h[i + 1..],
                None => return t,
            }
        } else {
            break;
        }
    }
    let end = h
        .find(|c: char| !(c.is_alphanumeric() || "_./-~".contains(c)))
        .unwrap_or(h.len());
    let (run, rest) = h.split_at(end);
    if run.is_empty() || run == "func" || run == "struct" || run == "interface" {
        return t;
    }
    if cx.tparams.iter().any(|p| p == run) {
        t.origin = Origin::TypeParam;
        return t;
    }
    match run.rfind('.') {
        Some(i) => {
            let (path, name) = (&run[..i], &run[i + 1..]);
            let internal = !cx.module.is_empty()
                && (path == cx.module
                    || path
                        .strip_prefix(cx.module)
                        .is_some_and(|r| r.starts_with('/')));
            let dotted = path.split('/').next().is_some_and(|f| f.contains('.'));
            if internal {
                // Own-module names are Internal even when the dump lacks them (a package
                // outside the analysed set); only names the dump declares get a target.
                t.origin = Origin::Internal;
                let id = format!("{path}.{name}");
                if cx.known.contains(&id) {
                    t.target = Some(id);
                }
            } else {
                t.origin = if dotted {
                    Origin::External
                } else {
                    Origin::Builtin
                };
            }
        }
        None => {
            if PREDECLARED.contains(&run) {
                t.origin = Origin::Builtin;
            }
        }
    }
    if let Some(inner) = rest.strip_prefix('[')
        && let Some(i) = matching_bracket(rest)
        && i == rest.len() - 1
    {
        t.args = split_top(&inner[..inner.len() - 1], ',')
            .iter()
            .map(|a| type_ref(cx, a))
            .collect();
    }
    t
}

/// Reads the pkg.go.dev page layout into the same structures the JSON dump uses.
mod html {
    use super::*;
    use scraper::{ElementRef, Html, Selector, node::Node};
    use std::collections::BTreeMap;

    type Links = BTreeMap<String, String>;

    fn sel(s: &str) -> Selector {
        Selector::parse(s).expect("static selector")
    }

    fn ws(s: &str) -> String {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn has_class(e: &ElementRef, c: &str) -> bool {
        e.value()
            .attr("class")
            .is_some_and(|v| v.split_whitespace().any(|x| x == c))
    }

    /// Remove a `@version` element (`example.com/lib@v0.0.0/internal/store`) from a link path.
    fn drop_version(path: &str) -> String {
        path.split('/')
            .map(|seg| seg.split('@').next().unwrap_or(seg))
            .collect::<Vec<_>>()
            .join("/")
    }

    /// `href` of a type link as `import/path.Name`; own-package links have no path.
    fn href_target(href: &str, own: &str) -> Option<String> {
        let href = href
            .strip_prefix("https://pkg.go.dev")
            .or_else(|| href.strip_prefix("http://pkg.go.dev"))
            .unwrap_or(href);
        let (path, frag) = href.split_once('#')?;
        if frag.is_empty() || frag.contains('.') {
            return None;
        }
        let path = path.trim_start_matches('/');
        let path = drop_version(path);
        let path = if path.is_empty() { own } else { path.as_str() };
        if path == "builtin" {
            return Some(frag.to_string());
        }
        Some(format!("{path}.{frag}"))
    }

    /// Text of an element; every type link is recorded in `links` as written -> qualified.
    fn flatten(e: ElementRef, own: &str, links: &mut Links) -> String {
        let mut out = String::new();
        // pkgsite writes `pkg.Name` as two links (`pkg` -> package page, `Name` -> `#Name`) with a
        // bare "." between them; remember the package link so the pair is recorded as `pkg.Name`.
        let (mut pkg_link, mut dot_seen): (Option<String>, bool) = (None, false);
        for n in e.children() {
            match n.value() {
                Node::Text(t) => {
                    dot_seen = pkg_link.is_some() && &**t == ".";
                    if !dot_seen {
                        pkg_link = None;
                    }
                    out.push_str(t);
                }
                Node::Element(_) => {
                    let Some(c) = ElementRef::wrap(n) else {
                        continue;
                    };
                    let inner = flatten(c, own, links);
                    let href = c.value().attr("href");
                    if c.value().name() == "a"
                        && let Some(q) = href.and_then(|h| href_target(h, own))
                    {
                        if dot_seen && let Some(p) = &pkg_link {
                            links.insert(format!("{p}.{}", ws(&inner)), q.clone());
                        }
                        links.insert(ws(&inner), q);
                        pkg_link = None;
                    } else if c.value().name() == "a" && href.is_some_and(|h| !h.contains('#')) {
                        pkg_link = Some(ws(&inner));
                    } else {
                        pkg_link = None;
                    }
                    dot_seen = false;
                    out.push_str(&inner);
                }
                _ => {}
            }
        }
        out
    }

    fn qualify_run(run: &str, own: &str, links: &Links, scope: &[String]) -> String {
        if let Some(q) = links.get(run) {
            q.clone()
        } else if run.contains('.')
            || matches!(run, "func" | "struct" | "interface" | "map" | "chan")
            || PREDECLARED.contains(&run)
            || scope.iter().any(|s| s == run)
        {
            run.to_string()
        } else {
            format!("{own}.{run}")
        }
    }

    /// Spell every named type in `ty` with its import path.
    fn qualify(ty: &str, own: &str, links: &Links, scope: &[String]) -> String {
        let b: Vec<char> = ty.trim().chars().collect();
        let (mut out, mut i) = (String::new(), 0);
        while i < b.len() {
            let c = b[i];
            let start = i;
            if c.is_alphabetic() || c == '_' {
                while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_' || b[i] == '.') {
                    i += 1;
                }
                let run: String = b[start..i].iter().collect();
                // a name followed by `(` is an interface method, not a type
                let calls = b[i..].iter().find(|c| !c.is_whitespace()) == Some(&'(');
                if calls && !matches!(run.as_str(), "func") {
                    out.push_str(&run);
                } else {
                    out.push_str(&qualify_run(&run, own, links, scope));
                }
            } else if c.is_ascii_digit() {
                while i < b.len() && b[i].is_alphanumeric() {
                    out.push(b[i]);
                    i += 1;
                }
            } else {
                out.push(c);
                i += 1;
            }
        }
        out
    }

    /// Index of the bracket closing the one that opens `s`.
    fn matching(s: &str, open: char, close: char) -> Option<usize> {
        let mut depth = 0i32;
        for (i, c) in s.char_indices() {
            if c == open {
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
        }
        None
    }

    /// First whitespace outside brackets.
    fn top_space(s: &str) -> Option<usize> {
        let mut depth = 0i32;
        for (i, c) in s.char_indices() {
            match c {
                '[' | '(' | '{' => depth += 1,
                ']' | ')' | '}' => depth -= 1,
                c if c.is_whitespace() && depth == 0 => return Some(i),
                _ => {}
            }
        }
        None
    }

    fn is_ident(s: &str) -> bool {
        !s.is_empty()
            && !s.starts_with(|c: char| c.is_ascii_digit())
            && s.chars().all(|c| c.is_alphanumeric() || c == '_')
    }

    /// `a, b int`, `int, error`, `a int, b ...string`: (name, type) pairs and variadic.
    fn parse_params(s: &str) -> (Vec<P>, bool) {
        let mut items: Vec<(Option<String>, Option<String>)> = vec![];
        for piece in split_top(s, ',') {
            let named = top_space(&piece).and_then(|i| {
                let (n, t) = (&piece[..i], piece[i..].trim());
                (is_ident(n) && !matches!(n, "func" | "map" | "chan" | "struct" | "interface"))
                    .then(|| (n.to_string(), t.to_string()))
            });
            items.push(match named {
                Some((n, t)) => (Some(n), Some(t)),
                None if is_ident(&piece) => (Some(piece), None),
                None => (None, Some(piece)),
            });
        }
        let named_mode = items.iter().any(|(n, t)| n.is_some() && t.is_some());
        let mut out: Vec<P> = vec![];
        let mut pending: Vec<String> = vec![];
        for (n, t) in items {
            match (n, t) {
                (Some(n), Some(t)) => {
                    for p in pending.drain(..) {
                        out.push(P {
                            name: p,
                            ty: t.clone(),
                        });
                    }
                    out.push(P { name: n, ty: t });
                }
                (Some(n), None) if named_mode => pending.push(n),
                (Some(n), None) => out.push(P {
                    name: String::new(),
                    ty: n,
                }),
                (None, Some(t)) => out.push(P {
                    name: String::new(),
                    ty: t,
                }),
                (None, None) => {}
            }
        }
        let variadic = out.last().is_some_and(|p| p.ty.starts_with("..."));
        if variadic && let Some(p) = out.last_mut() {
            p.ty = format!("[]{}", &p.ty[3..]);
        }
        (out, variadic)
    }

    fn qualify_all(ps: &mut [P], own: &str, links: &Links, scope: &[String]) {
        for p in ps {
            p.ty = qualify(&p.ty, own, links, scope);
        }
    }

    /// `(params) results` with the type parameters and scope already known.
    fn parse_sig(
        s: &str,
        type_params: Vec<P>,
        scope: &[String],
        own: &str,
        links: &Links,
    ) -> Option<Sig> {
        let s = s.trim();
        let close = matching(s, '(', ')')?;
        let (mut params, variadic) = parse_params(&s[1..close]);
        qualify_all(&mut params, own, links, scope);
        let res = s[close + 1..].trim();
        let mut results = if res.is_empty() {
            vec![]
        } else if res.starts_with('(') {
            parse_params(&res[1..matching(res, '(', ')')?]).0
        } else {
            vec![P {
                name: String::new(),
                ty: res.to_string(),
            }]
        };
        qualify_all(&mut results, own, links, scope);
        Some(Sig {
            type_params,
            params,
            results,
            variadic,
        })
    }

    fn type_param_decls(inner: &str, own: &str, links: &Links) -> Vec<P> {
        let (mut tps, _) = parse_params(inner);
        let scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
        qualify_all(&mut tps, own, links, &scope);
        tps
    }

    fn ident_prefix(s: &str) -> &str {
        let end = s
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(s.len());
        &s[..end]
    }

    fn parse_func(decl: &str, doc: &str, vis: &str, own: &str, links: &Links) -> Option<Func> {
        let d = ws(decl);
        let rest = d.strip_prefix("func ")?;
        let (recv_raw, rest) = if rest.starts_with('(') {
            let i = matching(rest, '(', ')')?;
            let inner = rest[1..i].trim();
            let ty = match top_space(inner) {
                Some(j) if is_ident(&inner[..j]) => inner[j..].trim(),
                _ => inner,
            };
            (Some(ty.to_string()), rest[i + 1..].trim_start())
        } else {
            (None, rest)
        };
        let name = ident_prefix(rest);
        let mut rest = &rest[name.len()..];
        let mut tps = vec![];
        if rest.starts_with('[') {
            let i = matching(rest, '[', ']')?;
            tps = type_param_decls(&rest[1..i], own, links);
            rest = &rest[i + 1..];
        }
        let mut scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
        let recv_tps = recv_raw.as_deref().and_then(recv_tparams);
        scope.extend(recv_tps.unwrap_or_default());
        let sig = parse_sig(rest, tps, &scope, own, links)?;
        Some(Func {
            name: name.to_string(),
            ptr_recv: recv_raw.as_deref().is_some_and(|r| r.starts_with('*')),
            recv: recv_raw
                .map(|r| {
                    let names = recv_tparams(&r).unwrap_or_default();
                    qualify(&r, own, links, &names)
                })
                .unwrap_or_default(),
            sig,
            deprecated: String::new(),
            doc: doc.to_string(),
            visibility: vis.to_string(),
        })
    }

    fn strip_comment(line: &str) -> &str {
        match line.find("//") {
            Some(i) if !line[..i].contains('`') => line[..i].trim(),
            _ => line.trim(),
        }
    }

    /// The top-level entries of `{ ... }`. An entry that spans several lines (a multi-line
    /// interface or struct type) is joined into one line, so its nested lines stay with it.
    fn body_lines(body: &str) -> Vec<String> {
        let (mut depth, mut out, mut cur) = (0i32, vec![], String::new());
        for line in body.lines() {
            let l = strip_comment(line);
            if l.is_empty() {
                continue;
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(l);
            depth += l.matches(['{', '(']).count() as i32;
            depth -= l.matches(['}', ')']).count() as i32;
            if depth <= 0 {
                depth = 0;
                out.push(std::mem::take(&mut cur));
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        out
    }

    fn parse_type(decl: &str, doc: &str, vis: &str, own: &str, links: &Links) -> Option<Ty> {
        let d = decl.trim().strip_prefix("type ")?.trim_start();
        let name = ident_prefix(d);
        if name.is_empty() {
            return None;
        }
        let mut rest = d[name.len()..].trim_start();
        let mut tps = vec![];
        if rest.starts_with('[')
            && let Some(i) = matching(rest, '[', ']')
            && !rest[1..i].trim().is_empty()
            && !rest[1..i].starts_with(|c: char| c.is_ascii_digit())
        {
            tps = type_param_decls(&rest[1..i], own, links);
            rest = rest[i + 1..].trim_start();
        }
        let scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
        let mut ty = Ty {
            name: name.to_string(),
            kind: String::new(),
            type_params: tps,
            underlying: String::new(),
            alias_of: String::new(),
            fields: vec![],
            embeds: vec![],
            interface_methods: vec![],
            methods: vec![],
            deprecated: String::new(),
            doc: doc.to_string(),
            visibility: vis.to_string(),
        };
        let recv = {
            let names: Vec<&str> = scope.iter().map(String::as_str).collect();
            let args = if names.is_empty() {
                String::new()
            } else {
                format!("[{}]", names.join(", "))
            };
            format!("{own}.{name}{args}")
        };
        if let Some(r) = rest.strip_prefix("= ") {
            ty.kind = "alias".into();
            ty.alias_of = qualify(r, own, links, &scope);
        } else if rest.starts_with("struct") || rest.starts_with("interface") {
            let is_struct = rest.starts_with("struct");
            ty.kind = if is_struct { "struct" } else { "interface" }.into();
            let open = rest.find('{')?;
            let close = open + matching(&rest[open..], '{', '}')?;
            for line in body_lines(&rest[open + 1..close]) {
                let line = strip_comment(&line).to_string();
                if line.is_empty() {
                    continue;
                }
                if is_struct {
                    parse_field(&line, own, links, &scope, &mut ty);
                } else {
                    parse_iface_line(&line, &recv, own, links, &scope, vis, &mut ty);
                }
            }
        } else {
            ty.kind = "defined".into();
            ty.underlying = qualify(rest, own, links, &scope);
        }
        for f in &mut ty.fields {
            f.visibility = vis.to_string();
        }
        Some(ty)
    }

    fn parse_field(line: &str, own: &str, links: &Links, scope: &[String], ty: &mut Ty) {
        let (line, tag) = match line.find('`') {
            Some(i) => (line[..i].trim(), line[i..].trim().to_string()),
            None => (line.trim(), String::new()),
        };
        let fty = |t: &str| qualify(t, own, links, scope);
        match top_space(line) {
            None => {
                let t = fty(line);
                let bare = t.trim_start_matches('*');
                let bare = bare.split('[').next().unwrap_or(bare);
                let name = bare.rsplit('.').next().unwrap_or(bare).to_string();
                ty.fields.push(Field {
                    name,
                    ty: t,
                    tag,
                    embedded: true,
                    visibility: "public".into(),
                });
            }
            Some(_) => {
                let mut names = vec![];
                let mut rest = line;
                while let Some(i) = top_space(rest) {
                    let word = &rest[..i];
                    names.push(word.trim_end_matches(',').to_string());
                    rest = rest[i..].trim_start();
                    if !word.ends_with(',') {
                        break;
                    }
                }
                for n in names {
                    ty.fields.push(Field {
                        name: n,
                        ty: fty(rest),
                        tag: tag.clone(),
                        embedded: false,
                        visibility: "public".into(),
                    });
                }
            }
        }
    }

    fn parse_iface_line(
        line: &str,
        recv: &str,
        own: &str,
        links: &Links,
        scope: &[String],
        vis: &str,
        ty: &mut Ty,
    ) {
        let name = ident_prefix(line);
        let rest = &line[name.len()..];
        if !name.is_empty() && rest.starts_with('(') {
            if let Some(sig) = parse_sig(rest, vec![], scope, own, links) {
                ty.interface_methods.push(Func {
                    name: name.to_string(),
                    recv: recv.to_string(),
                    ptr_recv: false,
                    sig,
                    deprecated: String::new(),
                    doc: String::new(),
                    visibility: vis.to_string(),
                });
            }
        } else if !line.contains('|') && !line.starts_with('~') {
            ty.embeds.push(qualify(line, own, links, scope));
        }
    }

    fn untyped(value: &str) -> &'static str {
        // a signed literal (`-1`, `+2.5`) is still an untyped number
        let v = value.trim().trim_start_matches(['-', '+']).trim_start();
        if v.starts_with('"') || v.starts_with('`') {
            "untyped string"
        } else if v.starts_with('\'') {
            "untyped rune"
        } else if v == "true" || v == "false" {
            "untyped bool"
        } else if v.starts_with(|c: char| c.is_ascii_digit()) || v.starts_with(".5") {
            if v.contains('.') {
                "untyped float"
            } else {
                "untyped int"
            }
        } else {
            ""
        }
    }

    /// `const X = 1`, `var Y T`, or a parenthesised group of them.
    fn parse_values(decl: &str, doc: &str, vis: &str, own: &str, links: &Links) -> Vec<Val> {
        let d = decl.trim();
        let (kind, rest) = if let Some(r) = d.strip_prefix("const") {
            ("const", r)
        } else if let Some(r) = d.strip_prefix("var") {
            ("var", r)
        } else {
            return vec![];
        };
        let rest = rest.trim();
        let lines: Vec<String> = match rest.strip_prefix('(') {
            Some(g) => body_lines(g.trim_end().trim_end_matches(')')),
            None => vec![rest.to_string()],
        };
        let mut out = vec![];
        for line in lines {
            let line = strip_comment(&line);
            if line.is_empty() {
                continue;
            }
            let (left, value) = match line.split_once('=') {
                Some((l, v)) => (l.trim(), v.trim()),
                None => (line, ""),
            };
            let mut names = vec![];
            let mut rest = left;
            loop {
                let word = ident_prefix(rest);
                if word.is_empty() {
                    break;
                }
                names.push(word.to_string());
                rest = rest[word.len()..].trim_start();
                match rest.strip_prefix(',') {
                    Some(r) => rest = r.trim_start(),
                    None => break,
                }
            }
            let ty = if rest.is_empty() {
                untyped(value).to_string()
            } else {
                qualify(rest, own, links, &[])
            };
            for n in names {
                out.push(Val {
                    name: n,
                    kind: kind.into(),
                    ty: ty.clone(),
                    value: value.to_string(),
                    deprecated: String::new(),
                    doc: doc.to_string(),
                    visibility: vis.to_string(),
                });
            }
        }
        out
    }

    /// The declaration `<pre>` and doc paragraphs that follow a heading or a values `<pre>`.
    fn following(
        el: ElementRef,
        own: &str,
        links: &mut Links,
    ) -> (Option<String>, String, Vec<String>) {
        let (mut decl, mut docs, mut extra) = (None, vec![], vec![]);
        for sib in el.next_siblings().filter_map(ElementRef::wrap) {
            let pre = match sib.value().name() {
                "pre" => Some(sib),
                "div" if has_class(&sib, "Documentation-declaration") => {
                    sib.select(&sel("pre")).next()
                }
                "p" => {
                    docs.push(ws(&flatten(sib, own, links)));
                    continue;
                }
                "ul" | "ol" => continue,
                _ => break,
            };
            if let Some(pre) = pre {
                let text = flatten(pre, own, links);
                if decl.is_none() {
                    decl = Some(text);
                } else {
                    extra.push(text);
                }
            }
        }
        (decl, docs.join("\n\n"), extra)
    }

    pub(super) fn parse_page(page: &str) -> anyhow::Result<(Pkg, Vec<String>)> {
        let doc = Html::parse_document(page);
        let title = doc
            .select(&sel("title"))
            .next()
            .map(|t| ws(&t.text().collect::<String>()))
            .unwrap_or_default();
        let from_header = doc
            .select(&sel("[data-test-id=\"UnitHeader-importPath\"]"))
            .next()
            .map(|e| ws(&e.text().collect::<String>()))
            .map(|t| {
                t.split_once(':')
                    .map_or(t.clone(), |(_, r)| r.trim().to_string())
            });
        let parts: Vec<&str> = title.split(" - ").collect();
        let path = from_header
            .or_else(|| {
                parts
                    .get(1)
                    .filter(|_| parts.len() >= 3)
                    .map(|p| p.to_string())
            })
            .filter(|p| !p.is_empty())
            .ok_or_else(|| {
                anyhow::anyhow!("go HTML page has no import path (pkg.go.dev layout)")
            })?;
        let name = parts
            .first()
            .and_then(|t| t.strip_suffix(" package"))
            .map(String::from)
            .unwrap_or_else(|| path.rsplit('/').next().unwrap_or(&path).to_string());
        let vis = if path.split('/').any(|s| s == "internal") {
            "internal"
        } else {
            "public"
        };
        let mut links = Links::new();
        let pkg_doc = doc
            .select(&sel(".Documentation-overview p"))
            .map(|p| ws(&flatten(p, &path, &mut links)))
            .collect::<Vec<_>>()
            .join("\n\n");

        let (mut types, mut funcs, mut values) = (vec![], vec![], vec![]);
        let mut methods: Vec<(String, Func)> = vec![];
        let mut warnings = vec![];
        for h in doc.select(&sel("h3[data-kind], h4[data-kind]")) {
            let id = h.value().attr("id").unwrap_or("").to_string();
            let mut links = Links::new();
            let (decl, docs, extra) = following(h, &path, &mut links);
            let Some(decl) = decl else {
                warnings.push(format!("{id}: no declaration block"));
                continue;
            };
            let parsed = match h.value().attr("data-kind").unwrap_or("") {
                "function" => parse_func(&decl, &docs, vis, &path, &links).map(|f| funcs.push(f)),
                "method" => parse_func(&decl, &docs, vis, &path, &links).map(|f| {
                    methods.push((id.split('.').next().unwrap_or("").to_string(), f));
                }),
                "type" => parse_type(&decl, &docs, vis, &path, &links).map(|t| types.push(t)),
                other => {
                    warnings.push(format!("{id}: unknown data-kind `{other}`"));
                    continue;
                }
            };
            if parsed.is_none() {
                warnings.push(format!("{id}: declaration not understood"));
            }
            for e in extra {
                values.extend(parse_values(&e, "", vis, &path, &links));
            }
        }
        for s in doc.select(&sel(
            "section.Documentation-constants, section.Documentation-variables",
        )) {
            for pre in s.select(&sel("pre")) {
                let mut links = Links::new();
                let text = flatten(pre, &path, &mut links);
                let docs = pre
                    .next_siblings()
                    .filter_map(ElementRef::wrap)
                    .take_while(|s| s.value().name() != "pre")
                    .filter(|s| s.value().name() == "p")
                    .map(|p| ws(&flatten(p, &path, &mut links)))
                    .collect::<Vec<_>>()
                    .join("\n\n");
                values.extend(parse_values(&text, &docs, vis, &path, &links));
            }
        }
        for (owner, m) in methods {
            match types.iter_mut().find(|t| t.name == owner) {
                Some(t) => t.methods.push(m),
                None => warnings.push(format!(
                    "method {}: receiver type {owner} not on page",
                    m.name
                )),
            }
        }
        let pkg = Pkg {
            import_path: path,
            name,
            doc: pkg_doc,
            visibility: vis.to_string(),
            types,
            funcs,
            values,
        };
        Ok((pkg, warnings))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str =
        include_str!("../../../languages/go/fixtures/samples/zitadel-go-subset.json");
    const M: &str = "github.com/zitadel/zitadel-go/v3";

    fn snap() -> Snapshot {
        adapt(SAMPLE).unwrap()
    }
    fn find<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
    }
    fn count(s: &Snapshot, k: Kind) -> usize {
        s.symbols.iter().filter(|x| x.kind == k).count()
    }

    #[test]
    fn counts_and_determinism() {
        let s = snap();
        assert_eq!(s.package, M);
        assert_eq!(s.language, "go");
        assert_eq!(count(&s, Kind::Package), 12);
        assert_eq!(count(&s, Kind::Function), 79);
        assert_eq!(count(&s, Kind::Struct), 24);
        assert_eq!(count(&s, Kind::Interface), 9);
        assert_eq!(count(&s, Kind::TypeAlias), 15);
        assert_eq!(count(&s, Kind::Constant) + count(&s, Kind::Variable), 21);
        assert!(s.symbols.iter().all(|x| x.visibility == Visibility::Public));
        assert!(s.symbols.windows(2).all(|w| w[0].id < w[1].id));
        let ids: std::collections::BTreeSet<_> = s.symbols.iter().map(|x| &x.id).collect();
        assert_eq!(ids.len(), s.symbols.len());
        assert_eq!(s, adapt(SAMPLE).unwrap());
    }

    #[test]
    fn function_with_params_and_results() {
        let s = snap();
        let f = find(&s, &format!("{M}/pkg/actions.ValidatePayloadWithTolerance"));
        assert_eq!(f.kind, Kind::Function);
        assert_eq!(f.parent.as_deref(), Some(&*format!("{M}/pkg/actions")));
        let sig = f.signature.as_ref().unwrap();
        let ps: Vec<_> = sig
            .params
            .iter()
            .map(|p| (p.name.as_str(), p.ty.as_ref().unwrap().text.as_str()))
            .collect();
        assert_eq!(
            ps,
            [
                ("payload", "[]byte"),
                ("header", "string"),
                ("signingKey", "string"),
                ("tolerance", "time.Duration")
            ]
        );
        assert_eq!(sig.params[3].ty.as_ref().unwrap().origin, Origin::Builtin);
        assert_eq!(sig.returns.as_ref().unwrap().text, "error");
        assert_eq!(sig.returns.as_ref().unwrap().origin, Origin::Builtin);
        assert!(
            f.docs
                .as_ref()
                .unwrap()
                .starts_with("ValidatePayloadWithTolerance validates")
        );
        // variadic
        let v = find(&s, &format!("{M}/pkg/actions.ComputeSignatureHeader"));
        let p = v.signature.as_ref().unwrap().params.last().unwrap();
        assert_eq!(p.kind, ParamKind::Variadic);
        assert_eq!(p.ty.as_ref().unwrap().text, "string");
    }

    #[test]
    fn generics_and_multiple_results() {
        let s = snap();
        let c = find(&s, &format!("{M}/pkg/authentication.Context"));
        assert_eq!(c.type_params.len(), 1);
        assert_eq!(c.type_params[0].name, "T");
        let b = &c.type_params[0].bounds[0];
        assert_eq!(b.text, format!("{M}/pkg/authentication.Ctx"));
        assert_eq!(b.origin, Origin::Internal);
        assert_eq!(
            b.target.as_deref(),
            Some(&*format!("{M}/pkg/authentication.Ctx"))
        );
        let m = find(
            &s,
            &format!("{M}/pkg/authentication.AuthenticationChecker.IsAuthenticated"),
        );
        assert_eq!(m.kind, Kind::Method);
        let r = m.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(r.text, "(T, error)");
        assert_eq!(r.args.len(), 2);
        assert_eq!(m.ext["results"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn struct_methods_and_embeds() {
        let s = snap();
        let m = find(
            &s,
            &format!("{M}/pkg/authentication.Authenticator.Authenticate"),
        );
        assert!(m.modifiers.contains(&"pointer-receiver".to_string()));
        assert_eq!(
            m.parent.as_deref(),
            Some(&*format!("{M}/pkg/authentication.Authenticator"))
        );
        let e = find(&s, &format!("{M}/pkg/authentication/oidc.Ctx"));
        assert_eq!(e.supertypes[0].relation, "embeds");
        assert_eq!(e.supertypes[0].ty.origin, Origin::Internal);
        let a = find(&s, &format!("{M}/pkg/authentication/oidc.DefaultContext"));
        assert!(a.modifiers.contains(&"alias".to_string()));
        assert!(a.ty.as_ref().unwrap().args.len() == 2);
        let d = find(&s, &format!("{M}/pkg/authentication.HandlerInitializer"));
        assert!(d.modifiers.contains(&"defined".to_string()));
    }

    #[test]
    fn type_params_predeclared_and_external_origins() {
        let s = snap();
        // (a) a receiver type parameter, through a tuple's args, is TypeParam with no target
        let c = find(
            &s,
            &format!("{M}/pkg/authentication.AuthenticationChecker.IsAuthenticated"),
        );
        let t = &c.signature.as_ref().unwrap().returns.as_ref().unwrap().args[0];
        assert_eq!(
            (t.text.as_str(), t.origin, t.target.as_deref()),
            ("T", Origin::TypeParam, None)
        );
        let g = find(&s, &format!("{M}/pkg/authentication.InMemorySessions.Get"));
        let t = &g.signature.as_ref().unwrap().returns.as_ref().unwrap().args[0];
        assert_eq!(t.origin, Origin::TypeParam);
        // a declaration's own type parameter is TypeParam wherever it is referenced
        let o = find(&s, &format!("{M}/pkg/authentication/oidc.Ctx"));
        assert_eq!(o.type_params[0].bounds[0].origin, Origin::External);
        // (b) predeclared identifiers are Builtin wherever they appear
        let mut refs = Vec::new();
        for sym in &s.symbols {
            let mut stack: Vec<&TypeRef> = sym.ty.iter().collect();
            stack.extend(sym.supertypes.iter().map(|x| &x.ty));
            stack.extend(sym.type_params.iter().flat_map(|p| &p.bounds));
            if let Some(sig) = &sym.signature {
                stack.extend(sig.params.iter().filter_map(|p| p.ty.as_ref()));
                stack.extend(sig.returns.iter());
            }
            while let Some(t) = stack.pop() {
                refs.push(t);
                stack.extend(&t.args);
            }
        }
        let predeclared: Vec<_> = refs
            .iter()
            .filter(|t| t.text == "error" || t.text == "any")
            .collect();
        assert!(!predeclared.is_empty());
        assert!(predeclared.iter().all(|t| t.origin == Origin::Builtin));
        // (c) an external type from another module stays External, with no target
        let ext = &o.type_params[0].bounds[0];
        assert_eq!(ext.text, "github.com/zitadel/oidc/v3/pkg/oidc.IDClaims");
        assert_eq!(
            (ext.origin, ext.target.as_deref()),
            (Origin::External, None)
        );
    }

    #[test]
    fn own_module_types_missing_from_dump_are_internal() {
        let json = r#"{"module":"ex.com/m","packages":[{"importPath":"ex.com/m/p","name":"p",
          "types":[{"name":"S","kind":"struct"}],
          "funcs":[{"name":"F","sig":{"typeParams":[{"name":"T","type":"~int | ~string"}],
            "params":[{"name":"a","type":"ex.com/m/q.Missing"},{"name":"b","type":"ex.com/m/p.S"},
                      {"name":"c","type":"T"},{"name":"d","type":"[]T"}],
            "results":[{"type":"github.com/x/y.Ext"}]}}]}]}"#;
        let s = adapt(json).unwrap();
        let f = find(&s, "ex.com/m/p.F");
        let sig = f.signature.as_ref().unwrap();
        let (a, b, c, d) = (
            &sig.params[0],
            &sig.params[1],
            &sig.params[2],
            &sig.params[3],
        );
        let a = a.ty.as_ref().unwrap();
        assert_eq!((a.origin, a.target.as_deref()), (Origin::Internal, None));
        let b = b.ty.as_ref().unwrap();
        assert_eq!(
            (b.origin, b.target.as_deref()),
            (Origin::Internal, Some("ex.com/m/p.S"))
        );
        assert_eq!(c.ty.as_ref().unwrap().origin, Origin::TypeParam);
        assert_eq!(d.ty.as_ref().unwrap().origin, Origin::TypeParam);
        assert_eq!(f.type_params[0].bounds[0].origin, Origin::Builtin);
        let r = sig.returns.as_ref().unwrap();
        assert_eq!((r.origin, r.target.as_deref()), (Origin::External, None));
    }

    #[test]
    fn values() {
        let s = snap();
        let c = find(&s, &format!("{M}/pkg/actions.DefaultTolerance"));
        assert_eq!(c.kind, Kind::Constant);
        assert_eq!(c.value.as_deref(), Some("300000000000"));
        assert_eq!(
            find(&s, &format!("{M}/pkg/actions.ErrTooOld")).kind,
            Kind::Variable
        );
        let u = find(&s, &format!("{M}/pkg/actions.SigningHeader"));
        assert_eq!(u.ty.as_ref().unwrap().origin, Origin::Builtin);
    }

    #[test]
    fn deprecated_and_tuples() {
        let json = r#"{"module":"ex.com/m","packages":[{"importPath":"ex.com/m/p","name":"p",
          "funcs":[{"name":"Old","sig":{"params":[],"results":[]},"deprecated":"use New.","doc":"Old.\n\nDeprecated: use New.\n"},
                   {"name":"Old2","sig":{"params":[],"results":[]},"doc":"X.\n\nDeprecated: gone\n"}],
          "types":[{"name":"S","kind":"struct","fields":[{"name":"A","type":"ex.com/m/p.S","tag":"`json:\"a\"`"},{"name":"B","type":"io.Reader","embedded":true}]},
                   {"name":"W","kind":"weird"}]}]}"#;
        let s = adapt(json).unwrap();
        assert_eq!(s.package, "ex.com/m");
        assert_eq!(
            find(&s, "ex.com/m/p.Old")
                .deprecated
                .as_ref()
                .unwrap()
                .message
                .as_deref(),
            Some("use New.")
        );
        assert_eq!(
            find(&s, "ex.com/m/p.Old2")
                .deprecated
                .as_ref()
                .unwrap()
                .message
                .as_deref(),
            Some("gone")
        );
        assert_eq!(find(&s, "ex.com/m/p.S").supertypes[0].ty.text, "io.Reader");
        assert_eq!(find(&s, "ex.com/m/p.S.A").ext["tag"], "`json:\"a\"`");
        assert_eq!(
            find(&s, "ex.com/m/p.S.A").ty.as_ref().unwrap().origin,
            Origin::Internal
        );
        assert_eq!(find(&s, "ex.com/m/p.W").kind, Kind::Other);
        assert_eq!(s.unresolved.len(), 1);
    }

    const LEAK: &str = include_str!("../../../languages/go/fixtures/samples/leakdemo.json");

    #[test]
    fn json_fields_without_a_slot_are_kept_in_ext() {
        let s = adapt(include_str!(
            "../../../languages/go/fixtures/samples/leakdemo.json"
        ))
        .unwrap();
        let t = s.symbols.iter().find(|x| x.kind == Kind::Struct).unwrap();
        assert_eq!(t.ext["kind"], "struct");
        assert!(t.ext.contains_key("visibility"));
    }

    #[test]
    fn leak_demo_hidden_types_are_visible() {
        let s = adapt(LEAK).unwrap();
        let lib = "example.com/lib";
        let st = find(&s, &format!("{lib}.state"));
        assert_eq!(st.visibility, Visibility::Private);
        let peek = find(&s, &format!("{lib}.Client.Peek"));
        assert_eq!(peek.visibility, Visibility::Public);
        let r = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(r.text, format!("*{lib}.state"));
        assert_eq!(
            (r.origin, r.target.as_deref()),
            (Origin::Internal, Some(&*format!("{lib}.state")))
        );
        let store = find(&s, &format!("{lib}/internal/store.Store"));
        assert_eq!(store.visibility, Visibility::Internal);
        assert_eq!(
            find(&s, &format!("{lib}/internal/store")).visibility,
            Visibility::Internal
        );
        let sr = find(&s, &format!("{lib}.Client.Store"))
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap();
        assert_eq!(sr.target.as_deref(), Some(&*store.id));
        let h = find(&s, &format!("{lib}.Client.Headers"));
        let hr = h.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(hr.text, "example.com/dep.Headers");
        assert_eq!((hr.origin, hr.target.as_deref()), (Origin::External, None));
        let t = find(&s, &format!("{lib}.Transport"));
        assert_eq!(
            (t.kind, t.visibility),
            (Kind::Interface, Visibility::Public)
        );
        let f = find(&s, &format!("{lib}.Client.Fetch"));
        assert_eq!(f.visibility, Visibility::Public);
    }

    const HTML_LIB: &str =
        include_str!("../../../languages/go/fixtures/samples/leakdemo-html-real/lib.html");
    const HTML_STORE: &str =
        include_str!("../../../languages/go/fixtures/samples/leakdemo-html-real/store.html");
    const LIB: &str = "example.com/lib";

    fn html_snap() -> Snapshot {
        adapt_html(&[HTML_LIB, HTML_STORE]).unwrap()
    }

    #[test]
    fn html_exported_api_matches_the_json_dump() {
        let (h, j) = (html_snap(), adapt(LEAK).unwrap());
        assert_eq!(h.package, j.package);
        assert!(h.source.tool.starts_with("godoc-html"));
        for sym in &h.symbols {
            let other = j
                .symbols
                .iter()
                .find(|x| x.id == sym.id)
                .unwrap_or_else(|| panic!("json lacks {}", sym.id));
            assert_eq!(
                (sym.kind, sym.visibility),
                (other.kind, other.visibility),
                "{}",
                sym.id
            );
            assert_eq!(sym.parent, other.parent, "{}", sym.id);
            if !sym.id.ends_with(".Peek") {
                assert_eq!(sym.signature, other.signature, "{}", sym.id);
            }
        }
        let json_ids: Vec<&str> = j
            .symbols
            .iter()
            .filter(|s| s.visibility != Visibility::Private)
            .map(|s| s.id.as_str())
            .collect();
        for id in json_ids {
            assert!(h.symbols.iter().any(|s| s.id == id), "html lacks {id}");
        }
    }

    #[test]
    fn html_leaks_survive() {
        let s = html_snap();
        let ret = |id: &str| {
            find(&s, id)
                .signature
                .as_ref()
                .unwrap()
                .returns
                .clone()
                .unwrap()
        };
        let peek = ret(&format!("{LIB}.Client.Peek"));
        assert_eq!(peek.text, format!("*{LIB}.state"));
        assert_eq!((peek.origin, peek.target), (Origin::Internal, None));
        assert!(s.symbols.iter().all(|x| x.name != "state"));
        let h = ret(&format!("{LIB}.Client.Headers"));
        assert_eq!(h.text, "example.com/dep.Headers");
        assert_eq!((h.origin, h.target), (Origin::External, None));
        let st = ret(&format!("{LIB}.Client.Store"));
        let store_id = format!("{LIB}/internal/store.Store");
        assert_eq!(st.target.as_deref(), Some(store_id.as_str()));
        assert_eq!(find(&s, &store_id).visibility, Visibility::Internal);
        assert_eq!(find(&s, &format!("{LIB}.Transport")).kind, Kind::Interface);
    }

    #[test]
    fn real_pkgsite_origins_and_visibility() {
        let s = html_snap();
        let sig = |id: &str| find(&s, id).signature.clone().unwrap();
        let ret = |id: &str| sig(id).returns.unwrap();
        let hdr = find(&s, &format!("{LIB}.Client.Headers"));
        assert_eq!(hdr.visibility, Visibility::Public);
        let h = ret(&hdr.id);
        assert_eq!(
            (h.text.as_str(), h.origin),
            ("example.com/dep.Headers", Origin::External)
        );
        let st = ret(&format!("{LIB}.Client.Store"));
        assert_eq!(st.text, format!("*{LIB}/internal/store.Store"));
        assert_eq!(st.origin, Origin::Internal);
        let fetch = ret(&format!("{LIB}.Client.Fetch"));
        assert_eq!(fetch.text, format!("{LIB}.Response"));
        assert_eq!(fetch.origin, Origin::Internal);
        assert_eq!(
            find(&s, &format!("{LIB}.Client.Fetch")).visibility,
            Visibility::Public
        );
        assert_eq!(
            find(&s, &format!("{LIB}.Response.Status")).kind,
            Kind::Field
        );
    }

    #[test]
    fn html_values_generics_and_variadics() {
        let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-constants"><pre>const (
	// A is first.
	A Mode = iota
	B
	C, D = 1, 2
)</pre><p>Modes.</p><pre>const Pi = 3.14</pre></section>
<section class="Documentation-variables"><pre>var ErrX = <a href="/errors#New">errors.New</a>("x")</pre></section>
<h3 id="Map" data-kind="function">func Map</h3>
<pre>func Map[T, U any](in []T, f func(T) U, rest ...<a href="/ex.com/m/p#Opt">Opt</a>) (out []U, err error)</pre>
<p>Map maps.</p><p>Deprecated: use Other.</p>
<h3 id="Box" data-kind="type">type Box</h3>
<pre>type Box[K comparable, V any] struct {
	Key K `json:"key"`
	<a href="/io#Reader">io.Reader</a>
	A, B <a href="/builtin#int">int</a>
}</pre>
<h4 id="Box.Get" data-kind="method">func (b *Box) Get</h4>
<pre>func (b *Box[K, V]) Get(k K) (V, <a href="/builtin#bool">bool</a>)</pre>
<h3 id="Kind" data-kind="type">type Kind</h3>
<pre>type Kind <a href="/builtin#int">int</a></pre>
<h3 id="Al" data-kind="type">type Al</h3>
<pre>type Al = <a href="/net/http#Client">http.Client</a></pre>
</body></html>"#;
        let s = adapt_html(&[page]).unwrap();
        let m = "ex.com/m/p";
        let f = find(&s, &format!("{m}.Map"));
        let sig = f.signature.as_ref().unwrap();
        assert_eq!(f.type_params.len(), 2);
        assert_eq!(sig.params.len(), 3);
        assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "[]T");
        assert_eq!(sig.params[0].ty.as_ref().unwrap().args.len(), 0);
        assert_eq!(sig.params[2].kind, ParamKind::Variadic);
        assert_eq!(sig.params[2].ty.as_ref().unwrap().text, format!("{m}.Opt"));
        assert_eq!(sig.returns.as_ref().unwrap().text, "([]U, error)");
        assert_eq!(
            f.deprecated.as_ref().unwrap().message.as_deref(),
            Some("use Other.")
        );
        let a = find(&s, &format!("{m}.A"));
        assert_eq!(a.kind, Kind::Constant);
        assert_eq!(a.ty.as_ref().unwrap().text, format!("{m}.Mode"));
        assert_eq!(find(&s, &format!("{m}.D")).value.as_deref(), Some("1, 2"));
        assert_eq!(
            find(&s, &format!("{m}.Pi")).ty.as_ref().unwrap().text,
            "untyped float"
        );
        assert_eq!(find(&s, &format!("{m}.ErrX")).kind, Kind::Variable);
        let b = find(&s, &format!("{m}.Box"));
        assert_eq!(b.kind, Kind::Struct);
        assert_eq!(b.supertypes[0].ty.text, "io.Reader");
        let key = find(&s, &format!("{m}.Box.Key"));
        assert_eq!(key.ty.as_ref().unwrap().origin, Origin::TypeParam);
        assert_eq!(key.ext["tag"], "`json:\"key\"`");
        assert_eq!(
            find(&s, &format!("{m}.Box.B")).ty.as_ref().unwrap().text,
            "int"
        );
        let g = find(&s, &format!("{m}.Box.Get"));
        assert_eq!(g.modifiers, ["pointer-receiver"]);
        assert_eq!(
            g.signature.as_ref().unwrap().params[0]
                .ty
                .as_ref()
                .unwrap()
                .origin,
            Origin::TypeParam
        );
        assert_eq!(find(&s, &format!("{m}.Kind")).modifiers, ["defined"]);
        assert_eq!(find(&s, &format!("{m}.Al")).modifiers, ["alias"]);
        assert!(
            s.unresolved
                .iter()
                .all(|u| !u.reason.contains("not understood"))
        );
    }

    #[test]
    fn html_multi_line_entries_stay_whole() {
        let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-variables"><pre>var (
	V9  interface{}
	V10 interface {
		M2()
		M()
	}
)</pre></section></body></html>"#;
        let s = adapt_html(&[page]).unwrap();
        let v10 = find(&s, "ex.com/m/p.V10").ty.as_ref().unwrap();
        assert_eq!(v10.text, "interface { M2() M() }");
        assert!(find(&s, "ex.com/m/p.V9").ty.is_some());
    }

    #[test]
    fn html_signed_untyped_constant_is_untyped() {
        let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-constants"><pre>const (
	C1 = "1"
	C2 = -1
	C3 = +2.5
)</pre></section></body></html>"#;
        let s = adapt_html(&[page]).unwrap();
        let ty = |id: &str| find(&s, id).ty.as_ref().unwrap().text.clone();
        assert_eq!(ty("ex.com/m/p.C1"), "untyped string");
        assert_eq!(ty("ex.com/m/p.C2"), "untyped int");
        assert_eq!(ty("ex.com/m/p.C3"), "untyped float");
    }

    #[test]
    fn html_interface_method_names_are_not_qualified() {
        let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-variables"><pre>var V11 interface{ M(<a href="/builtin#int">int</a>) }</pre></section></body></html>"#;
        let s = adapt_html(&[page]).unwrap();
        assert_eq!(
            find(&s, "ex.com/m/p.V11").ty.as_ref().unwrap().text,
            "interface{ M(int) }"
        );
    }

    #[test]
    fn html_unexported_type_chain_is_not_in_the_page() {
        // pkgsite drops unexported declarations, so z's change is unrecoverable.
        let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-variables"><pre>var Z w</pre></section></body></html>"#;
        let s = adapt_html(&[page]).unwrap();
        let ty = find(&s, "ex.com/m/p.Z").ty.clone().unwrap();
        assert_eq!(ty.text, "ex.com/m/p.w");
        assert!(s.symbols.iter().all(|x| x.id != ty.text));
    }

    #[test]
    fn html_interface_satisfaction_is_not_modelled() {
        // pkgsite v0.7.0 has no implements section, so no type gains an interface.
        let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<h3 id="I" data-kind="type">type I</h3>
<pre>type I interface{ M() }</pre>
<h3 id="S" data-kind="type">type S</h3>
<pre>type S struct{}</pre></body></html>"#;
        let s = adapt_html(&[page]).unwrap();
        assert!(find(&s, "ex.com/m/p.S").supertypes.is_empty());
    }

    #[test]
    fn html_without_an_import_path_errors() {
        assert!(adapt_html(&["<html><head><title>x</title></head></html>"]).is_err());
        assert!(adapt_html(&[]).is_err());
    }

    #[test]
    fn malformed_input_errors() {
        assert!(adapt("not json").is_err());
        assert!(adapt("{}").is_err());
        assert!(adapt(r#"{"packages":[{"name":"x"}]}"#).is_err());
    }
}
