//! Adapter for rustdoc JSON (`cargo +nightly rustdoc -- -Z unstable-options --output-format json`)
//! and for the HTML that stable `cargo doc --no-deps --lib` writes ([`adapt_html`]).
//!
//! # HTML input
//! The pages of one crate (`target/doc/<crate>/`). Item pages (`struct.X.html` and the other kinds)
//! give the declaration, fields, variants, members, impls and docs; module pages give the module
//! and its re-exports. Types are resolved through the page's links (`title` gives the item's path),
//! so origin and target match the JSON path where the page links to the item. Trait impls become
//! `implements` supertypes as in JSON. Auto-trait and blanket impls are listed by name in
//! `ext["auto_traits"]` and `ext["blanket_impls"]`. The root's `ext["html_gaps"]` lists what the
//! HTML cannot give (doc(hidden), derive markers, impls of local traits for foreign types, cfg
//! features beyond the rendered note, `as _` re-exports). Pages are read by their rustdoc
//! `generator` meta tag, so `all.html`, `help.html` and the source pages are skipped.
//!
//! JSON input: only `format_version` 61 is accepted; any other value is rejected with an error naming it.
//! The input is read as `serde_json::Value`, so no `rustdoc-types` dependency is needed.
//!
//! # Ids
//! `Symbol::id` is the effective public path from the crate root, spelled `crate::module::Item`.
//! Rustdoc item ids never appear in output. The public path set is computed by walking the
//! module tree from the root and following `pub use` items (renames, module re-exports and
//! globs, with explicit names shadowing glob names). An item reachable under several paths gets
//! one symbol: the path matching its definition path when that is public, otherwise the
//! shortest one (then lexicographically smallest). The other paths are listed in
//! `ext["reexported_as"]`. Members use their own separators so that a field and a getter of the
//! same name cannot collide: fields `Type.field` (tuple fields `Type.0`), enum variants
//! `Enum::Variant` (their fields `Enum::Variant.field`), methods, associated consts and trait
//! items `Type::name`, macros `path!`. If two symbols still share an id, the later ones get a
//! `#<kind>` suffix (or `@<impl type>` when only impl blocks differ).
//!
//! # Kinds
//! Crate root and modules are `Package` (`ext["rust_kind"] = "module"` for modules). Functions
//! and associated fns are `Function`, methods (with a `self` receiver) are `Method`. Variants
//! are `EnumCase`, `static` is `Variable` (modifier `static`), associated types are
//! `TypeAlias`, macros (`macro_rules!` and proc macros) are `Macro`. Re-exports of items from
//! other crates become `Other` symbols with `ext["reexport_of"]`.
//!
//! # Modifiers and annotations
//! Modifiers: `const`, `async`, `unsafe`, `extern "abi"`, `default` (provided trait method),
//! `static`, `mut`, `auto`, `non_exhaustive`. Annotations: `non_exhaustive`, `repr(..)`,
//! `must_use` (reason in `ext["must_use_reason"]`), `macro_export`, `no_mangle`,
//! `export_name = ".."`, `link_section = ".."`, `target_feature(enable = "..")`. Attributes the
//! format only carries as opaque text go to `ext["attrs_other"]`.
//!
//! # Generics
//! `type_params` hold declared type, lifetime (name starts with `'`) and const parameters.
//! Const parameter types are in `ext["const_params"]`. Where-clauses on a declared parameter
//! are merged into its `bounds`; every other predicate is rendered into `ext["where"]`.
//! Synthetic parameters created by `impl Trait` arguments are not listed (the type appears in
//! the parameter instead). Members of impl blocks carry `ext["impl_generics"]`,
//! `ext["impl_where"]` and `ext["impl_for"]`, since the impl's bounds gate the member.
//!
//! # Signatures
//! `self` is not a parameter; the receiver is `ext["self_receiver"] = {kind, text}` with kind
//! `value`, `ref`, `ref_mut` or `typed`. A unit return is `returns: None`. `throws` is empty.
//!
//! # Impls
//! Trait impls become `implements` (or `not_implements` for negative impls) supertypes on the
//! implementing symbol, with details (impl generics, where-clauses, derive marker, associated
//! items) in `ext["trait_impls"]`. Inherent impl members are emitted as members of the type.
//! Impls whose self type is not a reachable local item become `Extension` symbols with id
//! `impl Trait for Type`. Dropped: impls with `is_synthetic` (auto traits) or `blanket_impl`,
//! all items of foreign crates found in the index, and function-body-level details.
//!
//! # Other
//! Visibility: `public`, or `default` (inherited: variants, trait items) maps to `Public`;
//! `crate` and `restricted` map to `Internal`. Non-public items in the dump (produced with
//! `--document-private-items`) that no public path reaches are emitted under their definition
//! path (`crate::module::Item`), so public signatures that name them resolve. `internal` is set for `__`-prefixed names and
//! unstable items. `doc(hidden)` items are not in the input at all. Public items that no public
//! path reaches (private-in-public) are listed in `Snapshot::unresolved`, as is anything else
//! the adapter cannot map. TypeRef origin is `TypeParam` for generic parameters in scope (lifetimes
//! are not types and keep no origin), `Internal` for the analysed crate (also for a local item
//! the dump leaves out of `paths`, with no `target`), `Builtin` for `std`/`core`/`alloc`,
//! `External` for other crates; `target` is the public id for internal types and the full path
//! (`core::option::Option`) otherwise. `target`, `paths` and
//! `external_crates` are stored on the crate root (`ext["rustdoc_target"]` ...); every item is kept as
//! written in `ext["rustdoc_item"]`, items no symbol stores in the root's
//! `ext["rustdoc_index_unstored"]`. Output is sorted by id.

use crate::model::{
    Deprecation, Kind, Origin, Param, ParamKind, SCHEMA_VERSION, Signature, Snapshot, SourceInfo,
    Supertype, Symbol, TypeParam, TypeRef, Unresolved, Visibility,
};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// The only rustdoc JSON `format_version` this adapter understands.
const SUPPORTED_FORMAT_VERSION: u64 = 61;
const BUILTIN_CRATES: &[&str] = &["std", "core", "alloc", "proc_macro", "test"];

/// Convert rustdoc JSON (format_version 61) into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let root: Value = serde_json::from_str(input).context("rust: input is not valid JSON")?;
    let obj = root
        .as_object()
        .context("rust: top-level JSON value must be an object")?;
    let version = obj
        .get("format_version")
        .and_then(Value::as_u64)
        .context("rust: missing numeric `format_version` (supported: 61)")?;
    if version != SUPPORTED_FORMAT_VERSION {
        bail!(
            "rust: unsupported rustdoc JSON format_version {version}; only format_version \
             {SUPPORTED_FORMAT_VERSION} is supported"
        );
    }
    let root_id = obj
        .get("root")
        .and_then(Value::as_u64)
        .context("rust: missing `root`")?;
    let index = id_map(obj.get("index")).context("rust: missing or malformed `index`")?;
    let paths = id_map(obj.get("paths")).context("rust: missing or malformed `paths`")?;
    let mut crates = BTreeMap::new();
    if let Some(m) = obj.get("external_crates").and_then(Value::as_object) {
        for (k, v) in m {
            if let (Ok(id), Some(name)) = (k.parse::<u64>(), v["name"].as_str()) {
                crates.insert(id, name.to_string());
            }
        }
    }
    let root_item = index
        .get(&root_id)
        .copied()
        .context("rust: `root` is not present in `index`")?;
    let crate_name = root_item["name"]
        .as_str()
        .context("rust: root module has no name")?
        .to_string();

    let mut ctx = Ctx {
        index,
        paths,
        crates,
        crate_name: crate_name.clone(),
        reach: BTreeMap::new(),
        canon: BTreeMap::new(),
        private_parent: BTreeMap::new(),
        ext_reexports: vec![],
        emitted: RefCell::new(BTreeSet::new()),
        unresolved: RefCell::new(vec![]),
    };
    ctx.compute_reachability(root_id);

    let mut out = Out::default();
    ctx.emit_all(root_id, obj, &mut out);

    let mut symbols = out.finish(&ctx);
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    ctx.keep_snapshot_level(obj, &mut symbols);
    let mut unresolved = ctx.unresolved.into_inner();
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    unresolved.dedup_by(|a, b| a.symbol == b.symbol && a.reason == b.reason);
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "rust".into(),
        package: crate_name,
        source: SourceInfo {
            tool: "rustdoc-json".into(),
            tool_version: None,
            format_version: Some(version.to_string()),
        },
        symbols,
        unresolved,
    })
}

fn id_map(v: Option<&Value>) -> Option<BTreeMap<u64, &Value>> {
    let m = v?.as_object()?;
    let mut out = BTreeMap::new();
    for (k, v) in m {
        out.insert(k.parse::<u64>().ok()?, v);
    }
    Some(out)
}

/// A single-key tagged enum `{ "tag": payload }`.
fn tagged(v: &Value) -> Option<(&str, &Value)> {
    let m = v.as_object()?;
    if m.len() == 1 {
        m.iter().next().map(|(k, v)| (k.as_str(), v))
    } else {
        None
    }
}

fn st(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn item_kind(item: &Value) -> (&str, &Value) {
    tagged(&item["inner"]).unwrap_or(("unknown", &Value::Null))
}

fn is_public(item: &Value) -> bool {
    item["visibility"].as_str() == Some("public")
}

fn ns_of_kind(kind: &str) -> char {
    match kind {
        "function" | "constant" | "static" | "assoc_const" => 'v',
        "macro" | "proc_macro" | "proc_attribute" | "proc_derive" => 'm',
        _ => 't',
    }
}

struct Entry {
    name: String,
    target: Option<u64>,
    ns: char,
}

struct Ctx<'a> {
    index: BTreeMap<u64, &'a Value>,
    paths: BTreeMap<u64, &'a Value>,
    crates: BTreeMap<u64, String>,
    crate_name: String,
    /// item id -> public path -> id of the module the path goes through.
    reach: BTreeMap<u64, BTreeMap<String, u64>>,
    canon: BTreeMap<u64, String>,
    /// Non-public item id -> the module it is defined in (see `add_unreached`).
    private_parent: BTreeMap<u64, u64>,
    /// (path, container module, target id, name) of re-exported foreign items.
    ext_reexports: Vec<(String, u64, u64)>,
    /// Ids of index items whose raw JSON was stored on a symbol (`ext["rustdoc_item"]`).
    emitted: RefCell<BTreeSet<u64>>,
    unresolved: RefCell<Vec<Unresolved>>,
}

#[derive(Default)]
struct Acc {
    supertypes: Vec<Supertype>,
    impls: Vec<Value>,
}

#[derive(Default)]
struct Out {
    syms: Vec<Symbol>,
    acc: BTreeMap<String, Acc>,
}

struct ImplInfo {
    for_text: String,
    generics: String,
    wheres: Vec<String>,
}

impl Out {
    fn finish(mut self, ctx: &Ctx) -> Vec<Symbol> {
        for s in &mut self.syms {
            if let Some(a) = self.acc.remove(&s.id) {
                s.supertypes.extend(a.supertypes);
                let mut seen = BTreeSet::new();
                s.supertypes
                    .retain(|t| seen.insert((t.relation.clone(), t.ty.text.clone())));
                s.supertypes
                    .sort_by(|a, b| (&a.ty.text, &a.relation).cmp(&(&b.ty.text, &b.relation)));
                let mut impls = a.impls;
                impls.sort_by_key(|v| v.to_string());
                if !impls.is_empty() {
                    s.ext.insert("trait_impls".into(), Value::Array(impls));
                }
            }
        }
        // Resolve id collisions deterministically.
        let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, s) in self.syms.iter().enumerate() {
            groups.entry(s.id.clone()).or_default().push(i);
        }
        for (id, mut idxs) in groups {
            if idxs.len() < 2 {
                continue;
            }
            let impl_for = |s: &Symbol| {
                s.ext
                    .get("impl_for")
                    .and_then(Value::as_str)
                    .map(String::from)
            };
            if idxs.iter().all(|&i| impl_for(&self.syms[i]).is_some()) {
                for &i in &idxs {
                    let f = impl_for(&self.syms[i]).unwrap_or_default();
                    self.syms[i].id = format!("{id}@{f}");
                }
                continue;
            }
            idxs.sort_by_key(|&i| {
                let s = &self.syms[i];
                (kind_rank(s.kind), format!("{:?}", s.kind), impl_for(s))
            });
            for (n, &i) in idxs.iter().enumerate().skip(1) {
                let kind = format!("{:?}", self.syms[i].kind).to_lowercase();
                self.syms[i].id = if n == 1 {
                    format!("{id}#{kind}")
                } else {
                    format!("{id}#{kind}{n}")
                };
                ctx.unresolved.borrow_mut().push(Unresolved {
                    symbol: Some(self.syms[i].id.clone()),
                    reason: format!("id collision with `{id}`; disambiguated"),
                });
            }
        }
        self.syms
    }
}

fn kind_rank(k: Kind) -> u8 {
    match k {
        Kind::Package => 0,
        Kind::Struct | Kind::Enum | Kind::Union | Kind::Trait | Kind::TypeAlias => 1,
        Kind::Function | Kind::Method | Kind::Constant | Kind::Variable => 2,
        _ => 3,
    }
}

// ---------------------------------------------------------------------------------------
// Reachability (public paths)
// ---------------------------------------------------------------------------------------

impl Ctx<'_> {
    fn note(&self, symbol: Option<String>, reason: impl Into<String>) {
        self.unresolved.borrow_mut().push(Unresolved {
            symbol,
            reason: reason.into(),
        });
    }

    fn children(&self, id: u64) -> Vec<u64> {
        let Some(item) = self.index.get(&id) else {
            return vec![];
        };
        let (k, inner) = item_kind(item);
        let key = match k {
            "module" => "items",
            "enum" => "variants",
            _ => return vec![],
        };
        inner[key]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_u64).collect())
            .unwrap_or_default()
    }

    fn ns_of_target(&self, t: Option<u64>) -> char {
        let Some(t) = t else { return 't' };
        if let Some(item) = self.index.get(&t) {
            return ns_of_kind(item_kind(item).0);
        }
        self.paths
            .get(&t)
            .map(|p| ns_of_kind(st(&p["kind"])))
            .unwrap_or('t')
    }

    /// Public names visible in a module (or enum), explicit names shadowing glob imports.
    fn names_of(&self, mid: u64, stack: &mut Vec<u64>) -> Vec<Entry> {
        stack.push(mid);
        let mut explicit = vec![];
        let mut globs = vec![];
        let parent_is_enum = self
            .index
            .get(&mid)
            .is_some_and(|i| item_kind(i).0 == "enum");
        for cid in self.children(mid) {
            let Some(item) = self.index.get(&cid) else {
                continue;
            };
            let (k, inner) = item_kind(item);
            match k {
                "use" => {
                    if !is_public(item) {
                        continue;
                    }
                    let tid = inner["id"].as_u64();
                    if inner["is_glob"].as_bool() == Some(true) {
                        globs.push((tid, st(&inner["source"]).to_string()));
                    } else {
                        explicit.push(Entry {
                            name: st(&inner["name"]).to_string(),
                            target: tid,
                            ns: self.ns_of_target(tid),
                        });
                    }
                }
                "impl" | "struct_field" | "assoc_type" | "assoc_const" => {}
                "extern_crate" => {
                    if is_public(item) {
                        self.note(None, "`pub extern crate` re-export is not modelled");
                    }
                }
                _ => {
                    let name = item["name"].as_str();
                    if (is_public(item) || (parent_is_enum && k == "variant")) && name.is_some() {
                        explicit.push(Entry {
                            name: st(&item["name"]).to_string(),
                            target: Some(cid),
                            ns: ns_of_kind(k),
                        });
                    }
                }
            }
        }
        let mut seen: BTreeSet<(String, char)> =
            explicit.iter().map(|e| (e.name.clone(), e.ns)).collect();
        for (tid, source) in globs {
            let Some(t) = tid else { continue };
            if stack.contains(&t) {
                continue;
            }
            let local_container = self
                .index
                .get(&t)
                .is_some_and(|i| matches!(item_kind(i).0, "module" | "enum"));
            if local_container {
                for e in self.names_of(t, stack) {
                    if seen.insert((e.name.clone(), e.ns)) {
                        explicit.push(e);
                    }
                }
            } else {
                self.note(
                    None,
                    format!("glob re-export `{source}::*` of a foreign or unknown module is not expanded"),
                );
            }
        }
        stack.pop();
        explicit
    }

    fn walk(&mut self, mid: u64, prefix: &str, visited: &mut BTreeSet<(u64, String)>) {
        let entries = self.names_of(mid, &mut vec![]);
        for e in entries {
            let path = format!("{prefix}::{}", e.name);
            let Some(t) = e.target else {
                self.note(Some(path), "re-export without a resolvable target");
                continue;
            };
            if let Some(item) = self.index.get(&t) {
                let is_module = item_kind(item).0 == "module";
                self.reach.entry(t).or_default().insert(path.clone(), mid);
                if is_module && visited.insert((t, path.clone())) {
                    self.walk(t, &path, visited);
                }
            } else if self.paths.contains_key(&t) {
                self.ext_reexports.push((path, mid, t));
            } else {
                self.note(Some(path), "re-export target is unknown to the input");
            }
        }
    }

    fn defn_path(&self, id: u64) -> Option<String> {
        let p = self.paths.get(&id)?;
        if p["crate_id"].as_u64() != Some(0) {
            return None;
        }
        let segs: Vec<&str> = p["path"].as_array()?.iter().map(st).collect();
        if segs.is_empty() {
            return None;
        }
        let mut v = vec![self.crate_name.as_str()];
        v.extend(&segs[1..]);
        Some(v.join("::"))
    }

    fn compute_reachability(&mut self, root_id: u64) {
        let root_path = self.crate_name.clone();
        self.reach
            .entry(root_id)
            .or_default()
            .insert(root_path.clone(), root_id);
        let mut visited = BTreeSet::new();
        visited.insert((root_id, root_path.clone()));
        self.walk(root_id, &root_path, &mut visited);
        let ids: Vec<u64> = self.reach.keys().copied().collect();
        for id in ids {
            let kind = item_kind(self.index[&id]).0;
            if matches!(kind, "variant") {
                continue;
            }
            let set = &self.reach[&id];
            let defn = self.defn_path(id).filter(|d| set.contains_key(d));
            let pick = defn.unwrap_or_else(|| {
                set.keys()
                    .min_by_key(|p| (p.matches("::").count(), (*p).clone()))
                    .cloned()
                    .unwrap_or_default()
            });
            self.canon.insert(id, pick);
        }
        self.add_unreached(root_id);
    }

    /// Non-public items that no public path reaches (`pub(crate)`, private) are in the dump when
    /// it documents private items. Each gets its definition path (`crate::module::Item`), so a
    /// public signature that names one resolves to a symbol instead of being dropped. Public
    /// items that no path reaches are still reported as unresolved, not emitted.
    fn add_unreached(&mut self, root_id: u64) {
        let mut stack = vec![(root_id, self.crate_name.clone())];
        let mut seen = BTreeSet::new();
        while let Some((mid, prefix)) = stack.pop() {
            if !seen.insert(mid) {
                continue;
            }
            for cid in self.children(mid) {
                let Some(item) = self.index.get(&cid).copied() else {
                    continue;
                };
                let (k, _) = item_kind(item);
                let Some(name) = item["name"].as_str() else {
                    continue;
                };
                if item["crate_id"].as_u64() != Some(0) {
                    continue;
                }
                let path = format!("{prefix}::{name}");
                if k == "module" {
                    stack.push((cid, path.clone()));
                }
                let definition = matches!(
                    k,
                    "struct"
                        | "enum"
                        | "union"
                        | "trait"
                        | "trait_alias"
                        | "function"
                        | "constant"
                        | "static"
                        | "type_alias"
                        | "module"
                );
                if definition && !is_public(item) && !self.canon.contains_key(&cid) {
                    self.canon.insert(cid, path);
                    self.private_parent.insert(cid, mid);
                }
            }
        }
    }

    fn container_id(&self, id: u64) -> Option<String> {
        let path = self.canon.get(&id)?;
        if let Some(module) = self.private_parent.get(&id) {
            return self.canon.get(module).cloned();
        }
        let via = *self.reach.get(&id)?.get(path)?;
        if via == id {
            return None;
        }
        self.canon.get(&via).cloned()
    }

    fn reexported_as(&self, id: u64) -> Vec<String> {
        let canon = self.canon.get(&id);
        self.reach
            .get(&id)
            .map(|m| {
                m.keys()
                    .filter(|p| Some(*p) != canon)
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------------------
// Type rendering
// ---------------------------------------------------------------------------------------

impl Ctx<'_> {
    fn unknown(&self, what: &str, v: &Value) -> String {
        self.note(None, format!("unknown {what} shape: {v}"));
        format!("?{what}")
    }

    fn render_type(&self, ty: &Value) -> String {
        if let Some(s) = ty.as_str() {
            return if s == "infer" { "_".into() } else { s.into() };
        }
        let Some((k, v)) = tagged(ty) else {
            return self.unknown("type", ty);
        };
        match k {
            "primitive" | "generic" => st(v).to_string(),
            "resolved_path" => self.render_path(v),
            "borrowed_ref" => {
                let mut s = String::from("&");
                if let Some(l) = v["lifetime"].as_str() {
                    s.push_str(l);
                    s.push(' ');
                }
                if v["is_mutable"].as_bool() == Some(true) {
                    s.push_str("mut ");
                }
                s + &self.render_type(&v["type"])
            }
            "array" => format!("[{}; {}]", self.render_type(&v["type"]), st(&v["len"])),
            "slice" => format!("[{}]", self.render_type(v)),
            "tuple" => {
                let items: Vec<String> = v
                    .as_array()
                    .map(|a| a.iter().map(|t| self.render_type(t)).collect())
                    .unwrap_or_default();
                if items.len() == 1 {
                    format!("({},)", items[0])
                } else {
                    format!("({})", items.join(", "))
                }
            }
            "raw_pointer" => format!(
                "*{} {}",
                if v["is_mutable"].as_bool() == Some(true) {
                    "mut"
                } else {
                    "const"
                },
                self.render_type(&v["type"])
            ),
            "impl_trait" => format!("impl {}", self.render_bounds(v)),
            "dyn_trait" => {
                let mut parts: Vec<String> = v["traits"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|p| {
                                format!(
                                    "{}{}",
                                    self.render_hrtb(&p["generic_params"]),
                                    self.render_path(&p["trait"])
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if let Some(l) = v["lifetime"].as_str() {
                    parts.push(l.to_string());
                }
                format!("dyn {}", parts.join(" + "))
            }
            "function_pointer" => {
                let mut s = self.render_hrtb(&v["generic_params"]);
                let h = &v["header"];
                if h["is_unsafe"].as_bool() == Some(true) {
                    s.push_str("unsafe ");
                }
                let abi = abi_name(&h["abi"]);
                if abi != "rust" {
                    s.push_str(&format!("extern \"{abi}\" "));
                }
                let sig = &v["sig"];
                let mut inputs: Vec<String> = sig["inputs"]
                    .as_array()
                    .map(|a| a.iter().map(|p| self.render_type(&p[1])).collect())
                    .unwrap_or_default();
                if sig["is_c_variadic"].as_bool() == Some(true) {
                    inputs.push("...".into());
                }
                s.push_str(&format!("fn({})", inputs.join(", ")));
                if !sig["output"].is_null() {
                    s.push_str(&format!(" -> {}", self.render_type(&sig["output"])));
                }
                s
            }
            "qualified_path" => {
                let me = self.render_type(&v["self_type"]);
                let args = self.render_args(&v["args"]);
                if v["trait"].is_null() {
                    format!("<{me}>::{}{args}", st(&v["name"]))
                } else {
                    format!(
                        "<{me} as {}>::{}{args}",
                        self.render_path(&v["trait"]),
                        st(&v["name"])
                    )
                }
            }
            "pat" => self.render_type(&v["type"]),
            other => self.unknown(other, ty),
        }
    }

    fn render_hrtb(&self, params: &Value) -> String {
        let names: Vec<&str> = params
            .as_array()
            .map(|a| a.iter().map(|p| st(&p["name"])).collect())
            .unwrap_or_default();
        if names.is_empty() {
            String::new()
        } else {
            format!("for<{}> ", names.join(", "))
        }
    }

    fn render_path(&self, p: &Value) -> String {
        let name = st(&p["path"]).replace("$crate::", "");
        format!("{name}{}", self.render_args(&p["args"]))
    }

    fn render_args(&self, a: &Value) -> String {
        let Some((k, v)) = tagged(a) else {
            return String::new();
        };
        match k {
            "angle_bracketed" => {
                let mut parts: Vec<String> = v["args"]
                    .as_array()
                    .map(|x| x.iter().map(|g| self.render_generic_arg(g)).collect())
                    .unwrap_or_default();
                if let Some(cs) = v["constraints"].as_array() {
                    for c in cs {
                        let mut s = format!("{}{}", st(&c["name"]), self.render_args(&c["args"]));
                        match tagged(&c["binding"]) {
                            Some(("equality", t)) => {
                                s.push_str(" = ");
                                s.push_str(&self.render_term(t));
                            }
                            Some(("constraint", b)) => {
                                s.push_str(": ");
                                s.push_str(&self.render_bounds(b));
                            }
                            _ => {}
                        }
                        parts.push(s);
                    }
                }
                if parts.is_empty() {
                    String::new()
                } else {
                    format!("<{}>", parts.join(", "))
                }
            }
            "parenthesized" => {
                let inputs: Vec<String> = v["inputs"]
                    .as_array()
                    .map(|x| x.iter().map(|t| self.render_type(t)).collect())
                    .unwrap_or_default();
                let mut s = format!("({})", inputs.join(", "));
                if !v["output"].is_null() {
                    s.push_str(&format!(" -> {}", self.render_type(&v["output"])));
                }
                s
            }
            _ => "(..)".into(),
        }
    }

    fn render_term(&self, t: &Value) -> String {
        match tagged(t) {
            Some(("type", ty)) => self.render_type(ty),
            Some(("constant", c)) => st(&c["expr"]).to_string(),
            _ => self.unknown("term", t),
        }
    }

    fn render_generic_arg(&self, g: &Value) -> String {
        if g.as_str() == Some("infer") {
            return "_".into();
        }
        match tagged(g) {
            Some(("lifetime", l)) => st(l).to_string(),
            Some(("type", t)) => self.render_type(t),
            Some(("const", c)) => st(&c["expr"]).to_string(),
            _ => self.unknown("generic arg", g),
        }
    }

    fn render_bound(&self, b: &Value) -> String {
        match tagged(b) {
            Some(("trait_bound", tb)) => {
                let m = match st(&tb["modifier"]) {
                    "maybe" => "?",
                    "maybe_const" => "~const ",
                    _ => "",
                };
                format!(
                    "{}{m}{}",
                    self.render_hrtb(&tb["generic_params"]),
                    self.render_path(&tb["trait"])
                )
            }
            Some(("outlives", l)) => st(l).to_string(),
            Some(("use", u)) => {
                let items: Vec<String> = u
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|x| {
                                x.as_str()
                                    .map(String::from)
                                    .unwrap_or_else(|| x.to_string())
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                format!("use<{}>", items.join(", "))
            }
            _ => self.unknown("bound", b),
        }
    }

    fn render_bounds(&self, bs: &Value) -> String {
        bs.as_array()
            .map(|a| {
                a.iter()
                    .map(|b| self.render_bound(b))
                    .collect::<Vec<_>>()
                    .join(" + ")
            })
            .unwrap_or_default()
    }

    // -------------------------------------------------------------------------------
    // TypeRefs
    // -------------------------------------------------------------------------------

    fn origin_of(&self, id: Option<u64>, written: &str) -> (Origin, Option<String>) {
        let Some(id) = id else {
            return (Origin::Unknown, None);
        };
        let Some(p) = self.paths.get(&id) else {
            // Missing from `paths` (a subset dump): a local item is the package's own when the
            // index still lists it in the local crate, or when the path as written is local.
            let local_item = self
                .index
                .get(&id)
                .is_some_and(|i| i["crate_id"].as_u64() == Some(0));
            let first = written.split("::").next().unwrap_or("");
            let local_path =
                matches!(first, "crate" | "self" | "super") || first == self.crate_name;
            return if local_item || local_path {
                (Origin::Internal, None)
            } else {
                (Origin::Unknown, None)
            };
        };
        let full = p["path"]
            .as_array()
            .map(|a| a.iter().map(st).collect::<Vec<_>>().join("::"));
        let cid = p["crate_id"].as_u64().unwrap_or(u64::MAX);
        if cid == 0 {
            return (Origin::Internal, self.canon.get(&id).cloned());
        }
        let name = self.crates.get(&cid).map(String::as_str).unwrap_or("");
        if BUILTIN_CRATES.contains(&name) {
            (Origin::Builtin, full)
        } else if name.is_empty() {
            (Origin::Unknown, full)
        } else {
            (Origin::External, full)
        }
    }

    fn path_tref(&self, p: &Value) -> TypeRef {
        let (origin, target) = self.origin_of(p["id"].as_u64(), st(&p["path"]));
        let mut args = vec![];
        match tagged(&p["args"]) {
            Some(("angle_bracketed", v)) => {
                if let Some(a) = v["args"].as_array() {
                    for g in a {
                        if let Some(t) = g.get("type") {
                            args.push(self.tref(t));
                        }
                    }
                }
            }
            Some(("parenthesized", v)) => {
                if let Some(a) = v["inputs"].as_array() {
                    args.extend(a.iter().map(|t| self.tref(t)));
                }
                if !v["output"].is_null() {
                    args.push(self.tref(&v["output"]));
                }
            }
            _ => {}
        }
        let nullable = (target.as_deref() == Some("core::option::Option")).then_some(true);
        TypeRef {
            text: self.render_path(p),
            origin,
            target,
            args,
            nullable,
        }
    }

    fn tref(&self, ty: &Value) -> TypeRef {
        let text = self.render_type(ty);
        let Some((k, v)) = tagged(ty) else {
            return TypeRef::text(text);
        };
        let mut t = TypeRef::text(text);
        match k {
            "primitive" => {
                t.origin = Origin::Builtin;
                t.nullable = Some(false);
            }
            "resolved_path" => return self.path_tref(v),
            "borrowed_ref" | "raw_pointer" | "array" => {
                t.args = vec![self.tref(&v["type"])];
                t.nullable = Some(false);
            }
            "slice" => t.args = vec![self.tref(v)],
            "tuple" => {
                t.args = v
                    .as_array()
                    .map(|a| a.iter().map(|x| self.tref(x)).collect())
                    .unwrap_or_default();
                t.nullable = Some(false);
            }
            "impl_trait" => t.args = self.bound_args(v),
            "dyn_trait" => {
                t.args = v["traits"]
                    .as_array()
                    .map(|a| a.iter().map(|p| self.path_tref(&p["trait"])).collect())
                    .unwrap_or_default();
            }
            "pat" => return self.tref(&v["type"]),
            // A generic parameter in scope (rustdoc only emits these for declared ones). `Self`
            // is the implementing type, not a declared parameter, so it keeps `Unknown`.
            "generic" if st(v) != "Self" => t.origin = Origin::TypeParam,
            _ => {}
        }
        t
    }

    fn bound_args(&self, bs: &Value) -> Vec<TypeRef> {
        bs.as_array()
            .map(|a| a.iter().map(|b| self.bound_tref(b)).collect())
            .unwrap_or_default()
    }

    fn bound_tref(&self, b: &Value) -> TypeRef {
        let text = self.render_bound(b);
        if let Some(("trait_bound", tb)) = tagged(b) {
            let mut t = self.path_tref(&tb["trait"]);
            t.text = text;
            return t;
        }
        TypeRef::text(text)
    }
}

fn abi_name(v: &Value) -> String {
    let raw = match v {
        Value::String(s) => s.clone(),
        other => tagged(other)
            .map(|(k, _)| k.to_string())
            .unwrap_or_else(|| "rust".into()),
    };
    raw.to_lowercase()
}

// ---------------------------------------------------------------------------------------
// Generics
// ---------------------------------------------------------------------------------------

struct GenericsOut {
    params: Vec<TypeParam>,
    where_rest: Vec<String>,
    consts: BTreeMap<String, String>,
}

impl Ctx<'_> {
    fn convert_generics(&self, g: &Value) -> GenericsOut {
        let mut params: Vec<TypeParam> = vec![];
        let mut consts = BTreeMap::new();
        if let Some(arr) = g["params"].as_array() {
            for p in arr {
                let name = st(&p["name"]).to_string();
                let Some((k, v)) = tagged(&p["kind"]) else {
                    continue;
                };
                match k {
                    "lifetime" => params.push(TypeParam {
                        name,
                        bounds: v["outlives"]
                            .as_array()
                            .map(|a| a.iter().map(|l| TypeRef::text(st(l))).collect())
                            .unwrap_or_default(),
                        variance: None,
                        default: None,
                    }),
                    "type" => {
                        if v["is_synthetic"].as_bool() == Some(true) {
                            continue;
                        }
                        params.push(TypeParam {
                            name,
                            bounds: self.bound_args(&v["bounds"]),
                            variance: None,
                            default: (!v["default"].is_null()).then(|| self.tref(&v["default"])),
                        });
                    }
                    "const" => {
                        consts.insert(name.clone(), self.render_type(&v["type"]));
                        params.push(TypeParam {
                            name,
                            bounds: vec![],
                            variance: None,
                            default: v["default"].as_str().map(TypeRef::text),
                        });
                    }
                    _ => {
                        self.unknown("generic param", p);
                    }
                }
            }
        }
        let mut where_rest = vec![];
        if let Some(preds) = g["where_predicates"].as_array() {
            for pr in preds {
                let Some((k, v)) = tagged(pr) else { continue };
                match k {
                    "bound_predicate" => {
                        let plain = v["generic_params"].as_array().is_none_or(|a| a.is_empty());
                        let target = tagged(&v["type"])
                            .filter(|(k, _)| *k == "generic")
                            .map(|(_, n)| st(n));
                        let slot = target
                            .filter(|_| plain)
                            .and_then(|n| params.iter_mut().find(|p| p.name == n));
                        if let Some(slot) = slot {
                            slot.bounds.extend(self.bound_args(&v["bounds"]));
                            let mut seen = BTreeSet::new();
                            slot.bounds.retain(|b| seen.insert(b.text.clone()));
                        } else {
                            where_rest.push(format!(
                                "{}{}: {}",
                                self.render_hrtb(&v["generic_params"]),
                                self.render_type(&v["type"]),
                                self.render_bounds(&v["bounds"])
                            ));
                        }
                    }
                    "lifetime_predicate" => {
                        let lt = st(&v["lifetime"]);
                        let outl: Vec<TypeRef> = v["outlives"]
                            .as_array()
                            .map(|a| a.iter().map(|l| TypeRef::text(st(l))).collect())
                            .unwrap_or_default();
                        if let Some(slot) = params.iter_mut().find(|p| p.name == lt) {
                            slot.bounds.extend(outl);
                            let mut seen = BTreeSet::new();
                            slot.bounds.retain(|b| seen.insert(b.text.clone()));
                        } else {
                            let o: Vec<&str> = outl.iter().map(|t| t.text.as_str()).collect();
                            where_rest.push(format!("{lt}: {}", o.join(" + ")));
                        }
                    }
                    "eq_predicate" => where_rest.push(format!(
                        "{} == {}",
                        self.render_type(&v["lhs"]),
                        self.render_term(&v["rhs"])
                    )),
                    _ => {
                        self.unknown("where predicate", pr);
                    }
                }
            }
        }
        GenericsOut {
            params,
            where_rest,
            consts,
        }
    }

    fn apply_generics(&self, sym: &mut Symbol, g: &Value) {
        let out = self.convert_generics(g);
        sym.type_params = out.params;
        if !out.where_rest.is_empty() {
            sym.ext.insert("where".into(), json!(out.where_rest));
        }
        if !out.consts.is_empty() {
            sym.ext.insert("const_params".into(), json!(out.consts));
        }
    }

    /// `<T: Copy, 'a, const N: usize>` as written, for impl blocks.
    fn render_generics_decl(&self, g: &Value) -> String {
        let mut parts = vec![];
        for p in g["params"].as_array().into_iter().flatten() {
            let name = st(&p["name"]);
            match tagged(&p["kind"]) {
                Some(("lifetime", v)) => {
                    let o: Vec<&str> = v["outlives"]
                        .as_array()
                        .map(|a| a.iter().map(st).collect())
                        .unwrap_or_default();
                    parts.push(if o.is_empty() {
                        name.to_string()
                    } else {
                        format!("{name}: {}", o.join(" + "))
                    });
                }
                Some(("type", v)) => {
                    if v["is_synthetic"].as_bool() == Some(true) {
                        continue;
                    }
                    let mut s = name.to_string();
                    let b = self.render_bounds(&v["bounds"]);
                    if !b.is_empty() {
                        s.push_str(&format!(": {b}"));
                    }
                    if !v["default"].is_null() {
                        s.push_str(&format!(" = {}", self.render_type(&v["default"])));
                    }
                    parts.push(s);
                }
                Some(("const", v)) => {
                    let mut s = format!("const {name}: {}", self.render_type(&v["type"]));
                    if let Some(d) = v["default"].as_str() {
                        s.push_str(&format!(" = {d}"));
                    }
                    parts.push(s);
                }
                _ => {}
            }
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!("<{}>", parts.join(", "))
        }
    }

    fn render_where(&self, g: &Value) -> Vec<String> {
        let mut out = vec![];
        for pr in g["where_predicates"].as_array().into_iter().flatten() {
            match tagged(pr) {
                Some(("bound_predicate", v)) => out.push(format!(
                    "{}{}: {}",
                    self.render_hrtb(&v["generic_params"]),
                    self.render_type(&v["type"]),
                    self.render_bounds(&v["bounds"])
                )),
                Some(("lifetime_predicate", v)) => {
                    let o: Vec<&str> = v["outlives"]
                        .as_array()
                        .map(|a| a.iter().map(st).collect())
                        .unwrap_or_default();
                    out.push(format!("{}: {}", st(&v["lifetime"]), o.join(" + ")));
                }
                Some(("eq_predicate", v)) => out.push(format!(
                    "{} == {}",
                    self.render_type(&v["lhs"]),
                    self.render_term(&v["rhs"])
                )),
                _ => {}
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------------------
// Symbol construction
// ---------------------------------------------------------------------------------------

fn render_repr(r: &Value) -> String {
    let mut parts = vec![];
    match st(&r["kind"]) {
        "c" => parts.push("C".to_string()),
        "transparent" => parts.push("transparent".to_string()),
        "simd" => parts.push("simd".to_string()),
        _ => {}
    }
    if let Some(i) = r["int"].as_str() {
        parts.push(i.to_string());
    }
    if let Some(p) = r["packed"].as_u64() {
        parts.push(format!("packed({p})"));
    }
    if let Some(a) = r["align"].as_u64() {
        parts.push(format!("align({a})"));
    }
    if parts.is_empty() {
        parts.push("Rust".into());
    }
    format!("repr({})", parts.join(", "))
}

impl Ctx<'_> {
    /// Keeps the item exactly as rustdoc wrote it (ids, spans, flags the model has no slot for).
    fn keep_raw(&self, item: &Value, s: &mut Symbol) {
        if let Some(id) = item["id"].as_u64() {
            self.emitted.borrow_mut().insert(id);
        }
        s.ext.insert("rustdoc_item".into(), item.clone());
    }

    /// The model has no snapshot-level `ext`, so the crate root carries what belongs to the whole
    /// dump: `target`, `paths`, `external_crates` and every index item no symbol stores itself
    /// (impl blocks folded into `trait_impls`, hidden or unreachable items), each as written.
    fn keep_snapshot_level(&self, top: &serde_json::Map<String, Value>, symbols: &mut [Symbol]) {
        let Some(root) = symbols
            .iter_mut()
            .find(|s| s.ext.get("rust_kind") == Some(&json!("crate")))
        else {
            return;
        };
        for (key, field) in [
            ("rustdoc_target", "target"),
            ("rustdoc_paths", "paths"),
            ("rustdoc_external_crates", "external_crates"),
        ] {
            if let Some(v) = top.get(field).filter(|v| !v.is_null()) {
                root.ext.insert(key.into(), v.clone());
            }
        }
        let emitted = self.emitted.borrow();
        let rest: serde_json::Map<String, Value> = self
            .index
            .iter()
            .filter(|(id, _)| !emitted.contains(id))
            .map(|(id, v)| (id.to_string(), (*v).clone()))
            .collect();
        if !rest.is_empty() {
            root.ext
                .insert("rustdoc_index_unstored".into(), Value::Object(rest));
        }
    }

    fn base(
        &self,
        item: &Value,
        id: String,
        kind: Kind,
        name: &str,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = Symbol::new(id, kind, name);
        s.parent = parent;
        self.keep_raw(item, &mut s);
        s.docs = item["docs"].as_str().map(String::from);
        s.visibility = match item["visibility"].clone() {
            Value::String(v) if v == "public" || v == "default" => Visibility::Public,
            Value::String(v) if v == "crate" => Visibility::Internal,
            Value::Object(m) => {
                if let Some(r) = m.get("restricted") {
                    s.ext.insert(
                        "restricted_to".into(),
                        Value::String(st(&r["path"]).to_string()),
                    );
                }
                Visibility::Internal
            }
            _ => Visibility::Unknown,
        };
        if let Some(d) = item.get("deprecation").filter(|d| !d.is_null()) {
            s.deprecated = Some(Deprecation {
                message: d["note"].as_str().map(String::from),
                since: d["since"].as_str().map(String::from),
                for_removal: false,
            });
        }
        for key in ["stability", "const_stability"] {
            if let Some(v) = item.get(key).filter(|v| !v.is_null()) {
                s.ext.insert(key.into(), v.clone());
                if v.to_string().contains("unstable") {
                    s.internal = true;
                }
            }
        }
        if name.starts_with("__") {
            s.internal = true;
        }
        self.apply_attrs(item, &mut s);
        s
    }

    fn apply_attrs(&self, item: &Value, s: &mut Symbol) {
        let mut other = vec![];
        for a in item["attrs"].as_array().into_iter().flatten() {
            match a {
                Value::String(n) => match n.as_str() {
                    "non_exhaustive" => {
                        s.annotations.push("non_exhaustive".into());
                        s.modifiers.push("non_exhaustive".into());
                    }
                    "automatically_derived" => {}
                    o => s.annotations.push(o.to_string()),
                },
                _ => match tagged(a) {
                    Some(("repr", r)) => s.annotations.push(render_repr(r)),
                    Some(("must_use", r)) => {
                        s.annotations.push("must_use".into());
                        if let Some(reason) = r["reason"].as_str() {
                            s.ext.insert("must_use_reason".into(), json!(reason));
                        }
                    }
                    Some(("export_name", n)) => {
                        s.annotations.push(format!("export_name = \"{}\"", st(n)))
                    }
                    Some(("link_section", n)) => {
                        s.annotations.push(format!("link_section = \"{}\"", st(n)))
                    }
                    Some(("target_feature", t)) => {
                        let f: Vec<&str> = t["enable"]
                            .as_array()
                            .map(|a| a.iter().map(st).collect())
                            .unwrap_or_default();
                        s.annotations
                            .push(format!("target_feature(enable = \"{}\")", f.join(",")));
                    }
                    Some(("other", o)) => other.push(st(o).to_string()),
                    _ => other.push(a.to_string()),
                },
            }
        }
        s.annotations.sort();
        s.annotations.dedup();
        s.modifiers.dedup();
        other.sort();
        if !other.is_empty() {
            s.ext.insert("attrs_other".into(), json!(other));
        }
    }

    fn function_symbol(
        &self,
        item: &Value,
        f: &Value,
        id: String,
        parent: Option<String>,
        in_trait: bool,
        impl_info: Option<&ImplInfo>,
    ) -> Symbol {
        let name = st(&item["name"]);
        let sig = &f["sig"];
        let inputs = sig["inputs"].as_array().cloned().unwrap_or_default();
        let has_self = inputs.first().is_some_and(|p| st(&p[0]) == "self");
        let kind = if has_self {
            Kind::Method
        } else {
            Kind::Function
        };
        let mut s = self.base(item, id, kind, name, parent);
        let h = &f["header"];
        for (flag, word) in [
            ("is_const", "const"),
            ("is_async", "async"),
            ("is_unsafe", "unsafe"),
        ] {
            if h[flag].as_bool() == Some(true) {
                s.modifiers.push(word.into());
            }
        }
        let abi = abi_name(&h["abi"]);
        if abi != "rust" {
            s.modifiers.push(format!("extern \"{abi}\""));
        }
        if in_trait && f["has_body"].as_bool() == Some(true) {
            s.modifiers.push("default".into());
        }
        self.apply_generics(&mut s, &f["generics"]);
        let mut params = vec![];
        for (i, p) in inputs.iter().enumerate() {
            if i == 0 && has_self {
                let ty = &p[1];
                let (rk, text) = match tagged(ty) {
                    Some(("generic", n)) if st(n) == "Self" => ("value", "self".to_string()),
                    Some(("borrowed_ref", r))
                        if tagged(&r["type"]) == Some(("generic", &json!("Self"))) =>
                    {
                        let lt = r["lifetime"]
                            .as_str()
                            .map(|l| format!("{l} "))
                            .unwrap_or_default();
                        if r["is_mutable"].as_bool() == Some(true) {
                            ("ref_mut", format!("&{lt}mut self"))
                        } else {
                            ("ref", format!("&{lt}self"))
                        }
                    }
                    _ => ("typed", format!("self: {}", self.render_type(ty))),
                };
                s.ext
                    .insert("self_receiver".into(), json!({"kind": rk, "text": text}));
                continue;
            }
            params.push(Param {
                name: st(&p[0]).to_string(),
                kind: ParamKind::Positional,
                ty: Some(self.tref(&p[1])),
                optional: false,
                default: None,
            });
        }
        if sig["is_c_variadic"].as_bool() == Some(true) {
            params.push(Param {
                name: "...".into(),
                kind: ParamKind::Variadic,
                ty: None,
                optional: false,
                default: None,
            });
        }
        s.signature = Some(Signature {
            params,
            returns: (!sig["output"].is_null()).then(|| self.tref(&sig["output"])),
            throws: vec![],
        });
        if let Some(ii) = impl_info {
            s.ext.insert("impl_for".into(), json!(ii.for_text));
            if !ii.generics.is_empty() {
                s.ext.insert("impl_generics".into(), json!(ii.generics));
            }
            if !ii.wheres.is_empty() {
                s.ext.insert("impl_where".into(), json!(ii.wheres));
            }
        }
        s
    }

    /// Emit an associated const / assoc type / function belonging to a trait or inherent impl.
    fn assoc_symbol(
        &self,
        mid: u64,
        owner: &str,
        in_trait: bool,
        info: Option<&ImplInfo>,
    ) -> Option<Symbol> {
        let item = self.index.get(&mid)?;
        let (k, inner) = item_kind(item);
        let name = item["name"].as_str()?;
        if !in_trait && !is_public(item) {
            return None;
        }
        let id = format!("{owner}::{name}");
        let parent = Some(owner.to_string());
        let mut s = match k {
            "function" => self.function_symbol(item, inner, id, parent, in_trait, info),
            "assoc_const" => {
                let mut s = self.base(item, id, Kind::Constant, name, parent);
                s.ty = Some(self.tref(&inner["type"]));
                s.value = inner["value"].as_str().map(String::from);
                s
            }
            "assoc_type" => {
                let mut s = self.base(item, id, Kind::TypeAlias, name, parent);
                self.apply_generics(&mut s, &inner["generics"]);
                s.ty = (!inner["type"].is_null()).then(|| self.tref(&inner["type"]));
                if let Some(b) = inner["bounds"].as_array().filter(|b| !b.is_empty()) {
                    let texts: Vec<String> = b.iter().map(|x| self.render_bound(x)).collect();
                    s.ext.insert("assoc_bounds".into(), json!(texts));
                }
                s.ext.insert("rust_kind".into(), json!("assoc_type"));
                s
            }
            _ => {
                self.note(Some(id), format!("unmapped associated item kind `{k}`"));
                return None;
            }
        };
        if let (Some(ii), true) = (info, k != "function") {
            s.ext.insert("impl_for".into(), json!(ii.for_text));
        }
        Some(s)
    }
}

// ---------------------------------------------------------------------------------------
// Emission
// ---------------------------------------------------------------------------------------

impl Ctx<'_> {
    fn emit_all(&self, root_id: u64, top: &serde_json::Map<String, Value>, out: &mut Out) {
        let ids: Vec<u64> = self.canon.keys().copied().collect();
        for id in ids {
            self.emit_item(id, root_id, top, out);
        }
        for (path, container, target) in &self.ext_reexports {
            let p = self.paths[target];
            let full: Vec<&str> = p["path"]
                .as_array()
                .map(|a| a.iter().map(st).collect())
                .unwrap_or_default();
            let name = path.rsplit("::").next().unwrap_or(path);
            let mut s = Symbol::new(path.clone(), Kind::Other, name);
            s.visibility = Visibility::Public;
            s.parent = self.canon.get(container).cloned();
            let (origin, _) = self.origin_of(Some(*target), &full.join("::"));
            let mut t = TypeRef::text(full.join("::"));
            t.origin = origin;
            t.target = Some(full.join("::"));
            s.ty = Some(t);
            s.ext.insert("reexport_of".into(), json!(full.join("::")));
            s.ext.insert("rust_kind".into(), json!(st(&p["kind"])));
            out.syms.push(s);
        }
        self.emit_impls(out);
        self.report_unreachable();
    }

    fn report_unreachable(&self) {
        for (id, item) in &self.index {
            if item["crate_id"].as_u64() != Some(0) || self.canon.contains_key(id) {
                continue;
            }
            let (k, _) = item_kind(item);
            if matches!(
                k,
                "struct"
                    | "enum"
                    | "union"
                    | "trait"
                    | "trait_alias"
                    | "function"
                    | "constant"
                    | "static"
                    | "type_alias"
                    | "macro"
                    | "proc_macro"
                    | "module"
            ) && is_public(item)
                && !self.reach.contains_key(id)
                && self.is_toplevel_kind(*id)
            {
                self.note(
                    None,
                    format!(
                        "public {k} `{}` is not reachable by any public path (private-in-public); not emitted",
                        item["name"].as_str().unwrap_or("?")
                    ),
                );
            }
        }
    }

    /// True for items that live in a module namespace (not impl/trait members).
    fn is_toplevel_kind(&self, id: u64) -> bool {
        // Members of impls/traits are reported via their owners; those functions carry a
        // `paths` entry only when they are free items.
        self.paths
            .get(&id)
            .is_some_and(|p| p["crate_id"].as_u64() == Some(0))
    }

    fn emit_item(
        &self,
        id: u64,
        root_id: u64,
        top: &serde_json::Map<String, Value>,
        out: &mut Out,
    ) {
        let item = self.index[&id];
        let cid = self.canon[&id].clone();
        let (k, inner) = item_kind(item);
        let name = cid.rsplit("::").next().unwrap_or(&cid).to_string();
        let name = if id == root_id {
            self.crate_name.clone()
        } else {
            name
        };
        let parent = self.container_id(id);
        let reexports = self.reexported_as(id);
        let mut sym = match k {
            "module" => {
                let mut s = self.base(item, cid.clone(), Kind::Package, &name, parent);
                if id == root_id {
                    s.ext.insert("rust_kind".into(), json!("crate"));
                    s.ext.insert(
                        "crate_version".into(),
                        top.get("crate_version").cloned().unwrap_or(Value::Null),
                    );
                    s.ext.insert(
                        "includes_private".into(),
                        top.get("includes_private").cloned().unwrap_or(Value::Null),
                    );
                    if let Some(t) = top.get("target").and_then(|t| t.get("triple")) {
                        s.ext.insert("target_triple".into(), t.clone());
                    }
                } else {
                    s.ext.insert("rust_kind".into(), json!("module"));
                }
                s
            }
            "struct" | "union" => {
                let kind = if k == "struct" {
                    Kind::Struct
                } else {
                    Kind::Union
                };
                let mut s = self.base(item, cid.clone(), kind, &name, parent);
                self.apply_generics(&mut s, &inner["generics"]);
                let mut field_ids: Vec<Option<u64>> = vec![];
                if k == "union" {
                    field_ids = inner["fields"]
                        .as_array()
                        .map(|a| a.iter().map(Value::as_u64).collect())
                        .unwrap_or_default();
                    if inner["has_stripped_fields"].as_bool() == Some(true) {
                        s.ext.insert("has_stripped_fields".into(), json!(true));
                    }
                } else if let Some(("plain", p)) = tagged(&inner["kind"]) {
                    s.ext.insert("struct_kind".into(), json!("plain"));
                    field_ids = p["fields"]
                        .as_array()
                        .map(|a| a.iter().map(Value::as_u64).collect())
                        .unwrap_or_default();
                    if p["has_stripped_fields"].as_bool() == Some(true) {
                        s.ext.insert("has_stripped_fields".into(), json!(true));
                    }
                } else if let Some(("tuple", t)) = tagged(&inner["kind"]) {
                    s.ext.insert("struct_kind".into(), json!("tuple"));
                    field_ids = t
                        .as_array()
                        .map(|a| a.iter().map(Value::as_u64).collect())
                        .unwrap_or_default();
                    let stripped: Vec<usize> = field_ids
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| f.is_none())
                        .map(|(i, _)| i)
                        .collect();
                    if !stripped.is_empty() {
                        s.ext.insert("has_stripped_fields".into(), json!(true));
                        s.ext.insert("stripped_positions".into(), json!(stripped));
                    }
                } else {
                    s.ext.insert("struct_kind".into(), json!("unit"));
                }
                let names = self.emit_fields(&field_ids, &cid, out);
                if !names.is_empty() {
                    s.ext.insert("fields".into(), json!(names));
                }
                s
            }
            "enum" => {
                let mut s = self.base(item, cid.clone(), Kind::Enum, &name, parent);
                self.apply_generics(&mut s, &inner["generics"]);
                if inner["has_stripped_variants"].as_bool() == Some(true) {
                    s.ext.insert("has_stripped_variants".into(), json!(true));
                }
                let mut vnames = vec![];
                for vid in inner["variants"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_u64)
                {
                    if let Some(n) = self.emit_variant(vid, &cid, out) {
                        vnames.push(n);
                    }
                }
                s.ext.insert("variants".into(), json!(vnames));
                s
            }
            "trait" | "trait_alias" => {
                let mut s = self.base(item, cid.clone(), Kind::Trait, &name, parent);
                self.apply_generics(&mut s, &inner["generics"]);
                if k == "trait_alias" {
                    s.ext.insert("rust_kind".into(), json!("trait_alias"));
                    s.kind = Kind::TypeAlias;
                }
                for b in inner["bounds"].as_array().into_iter().flatten() {
                    s.supertypes.push(Supertype {
                        relation: "extends".into(),
                        ty: self.bound_tref(b),
                    });
                }
                if inner["is_unsafe"].as_bool() == Some(true) {
                    s.modifiers.push("unsafe".into());
                }
                if inner["is_auto"].as_bool() == Some(true) {
                    s.modifiers.push("auto".into());
                }
                if let Some(d) = inner["is_dyn_compatible"].as_bool() {
                    s.ext.insert("dyn_compatible".into(), json!(d));
                }
                for mid in inner["items"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_u64)
                {
                    if let Some(m) = self.assoc_symbol(mid, &cid, true, None) {
                        out.syms.push(m);
                    }
                }
                s
            }
            "function" => self.function_symbol(item, inner, cid.clone(), parent, false, None),
            "constant" => {
                let mut s = self.base(item, cid.clone(), Kind::Constant, &name, parent);
                s.ty = Some(self.tref(&inner["type"]));
                let c = &inner["const"];
                s.value = c["value"]
                    .as_str()
                    .or_else(|| c["expr"].as_str())
                    .map(String::from);
                if let Some(e) = c["expr"].as_str() {
                    s.ext.insert("const_expr".into(), json!(e));
                }
                s
            }
            "static" => {
                let mut s = self.base(item, cid.clone(), Kind::Variable, &name, parent);
                s.modifiers.push("static".into());
                if inner["is_unsafe"].as_bool() == Some(true) {
                    s.modifiers.push("unsafe".into());
                }
                if inner["is_mutable"].as_bool() == Some(true) {
                    s.modifiers.push("mut".into());
                }
                s.ty = Some(self.tref(&inner["type"]));
                s.value = inner["expr"].as_str().map(String::from);
                s
            }
            "type_alias" => {
                let mut s = self.base(item, cid.clone(), Kind::TypeAlias, &name, parent);
                self.apply_generics(&mut s, &inner["generics"]);
                s.ty = Some(self.tref(&inner["type"]));
                s
            }
            "macro" => {
                let mut s = self.base(item, format!("{cid}!"), Kind::Macro, &name, parent);
                s.ext.insert("macro_text".into(), json!(st(inner)));
                s.ext.insert("rust_kind".into(), json!("macro_rules"));
                s
            }
            "proc_macro" => {
                let mut s = self.base(item, format!("{cid}!"), Kind::Macro, &name, parent);
                s.ext.insert("rust_kind".into(), json!("proc_macro"));
                s.ext
                    .insert("proc_macro_kind".into(), inner["kind"].clone());
                s.ext.insert("helpers".into(), inner["helpers"].clone());
                s
            }
            other => {
                self.note(Some(cid.clone()), format!("unmapped item kind `{other}`"));
                return;
            }
        };
        if !reexports.is_empty() {
            sym.ext.insert("reexported_as".into(), json!(reexports));
        }
        out.syms.push(sym);
    }

    fn emit_fields(&self, ids: &[Option<u64>], owner: &str, out: &mut Out) -> Vec<String> {
        let mut names = vec![];
        for (pos, f) in ids.iter().enumerate() {
            let Some(item) = f.and_then(|f| self.index.get(&f)) else {
                continue;
            };
            let name = item["name"]
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| pos.to_string());
            let inner = item_kind(item).1;
            let mut s = self.base(
                item,
                format!("{owner}.{name}"),
                Kind::Field,
                &name,
                Some(owner.to_string()),
            );
            s.ty = Some(self.tref(inner));
            out.syms.push(s);
            names.push(name);
        }
        names
    }

    fn emit_variant(&self, vid: u64, enum_id: &str, out: &mut Out) -> Option<String> {
        let item = self.index.get(&vid)?;
        let inner = item_kind(item).1;
        let name = st(&item["name"]).to_string();
        let id = format!("{enum_id}::{name}");
        let mut s = self.base(
            item,
            id.clone(),
            Kind::EnumCase,
            &name,
            Some(enum_id.to_string()),
        );
        s.visibility = Visibility::Public;
        let d = &inner["discriminant"];
        if !d.is_null() {
            s.value = d["value"]
                .as_str()
                .or_else(|| d["expr"].as_str())
                .map(String::from);
            if let Some(e) = d["expr"].as_str() {
                s.ext.insert("discriminant_expr".into(), json!(e));
            }
        }
        let fields: Vec<Option<u64>> = match tagged(&inner["kind"]) {
            Some(("tuple", t)) => {
                s.ext.insert("variant_kind".into(), json!("tuple"));
                t.as_array()
                    .map(|a| a.iter().map(Value::as_u64).collect())
                    .unwrap_or_default()
            }
            Some(("struct", p)) => {
                s.ext.insert("variant_kind".into(), json!("struct"));
                p["fields"]
                    .as_array()
                    .map(|a| a.iter().map(Value::as_u64).collect())
                    .unwrap_or_default()
            }
            _ => {
                s.ext.insert("variant_kind".into(), json!("plain"));
                vec![]
            }
        };
        let names = self.emit_fields(&fields, &id, out);
        if !names.is_empty() {
            s.ext.insert("fields".into(), json!(names));
        }
        let aliases = self.reexported_as(vid);
        if !aliases.is_empty() {
            s.ext.insert("reexported_as".into(), json!(aliases));
        }
        out.syms.push(s);
        Some(name)
    }

    fn emit_impls(&self, out: &mut Out) {
        for item in self.index.values() {
            if item["crate_id"].as_u64() != Some(0) {
                continue;
            }
            let (k, imp) = item_kind(item);
            if k != "impl" {
                continue;
            }
            if imp["is_synthetic"].as_bool() == Some(true) || !imp["blanket_impl"].is_null() {
                continue;
            }
            let for_ty = &imp["for"];
            let for_text = self.render_type(for_ty);
            let local = tagged(for_ty)
                .filter(|(k, _)| *k == "resolved_path")
                .and_then(|(_, p)| p["id"].as_u64())
                .and_then(|id| self.canon.get(&id))
                .cloned();
            let has_trait = !imp["trait"].is_null();
            let trait_text = has_trait.then(|| self.render_path(&imp["trait"]));
            let generics_text = self.render_generics_decl(&imp["generics"]);
            let wheres = self.render_where(&imp["generics"]);
            let owner = match &local {
                Some(o) => o.clone(),
                None => {
                    let id = match &trait_text {
                        Some(t) => format!("impl {t} for {for_text}"),
                        None => format!("impl {for_text}"),
                    };
                    let mut s = Symbol::new(id.clone(), Kind::Extension, id.clone());
                    s.visibility = Visibility::Public;
                    self.apply_generics(&mut s, &imp["generics"]);
                    if imp["is_unsafe"].as_bool() == Some(true) {
                        s.modifiers.push("unsafe".into());
                    }
                    s.ext.insert("impl_for".into(), json!(for_text));
                    s.ext.insert("rust_kind".into(), json!("impl"));
                    self.keep_raw(item, &mut s);
                    out.syms.push(s);
                    id
                }
            };
            let info = ImplInfo {
                for_text: for_text.clone(),
                generics: generics_text.clone(),
                wheres: wheres.clone(),
            };
            let item_ids: Vec<u64> = imp["items"]
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_u64).collect())
                .unwrap_or_default();
            if let Some(tt) = trait_text {
                let negative = imp["is_negative"].as_bool() == Some(true);
                let mut assoc = BTreeMap::new();
                let mut methods = vec![];
                for mid in item_ids {
                    let Some(m) = self.index.get(&mid) else {
                        continue;
                    };
                    let (mk, mi) = item_kind(m);
                    let n = st(&m["name"]).to_string();
                    match mk {
                        "assoc_type" => {
                            assoc.insert(n, self.render_type(&mi["type"]));
                        }
                        "assoc_const" => {
                            assoc.insert(n, st(&mi["value"]).to_string());
                        }
                        "function" => methods.push(n),
                        _ => {}
                    }
                }
                methods.sort();
                let derived = item["attrs"].as_array().is_some_and(|a| {
                    a.iter()
                        .any(|x| x.as_str() == Some("automatically_derived"))
                });
                let acc = out.acc.entry(owner).or_default();
                acc.supertypes.push(Supertype {
                    relation: if negative {
                        "not_implements"
                    } else {
                        "implements"
                    }
                    .into(),
                    ty: self.path_tref(&imp["trait"]),
                });
                acc.impls.push(json!({
                    "trait": tt,
                    "generics": generics_text,
                    "where": wheres,
                    "negative": negative,
                    "unsafe": imp["is_unsafe"].as_bool() == Some(true),
                    "derived": derived,
                    "assoc": assoc,
                    "methods": methods,
                }));
            } else {
                for mid in item_ids {
                    if let Some(s) = self.assoc_symbol(mid, &owner, false, Some(&info)) {
                        out.syms.push(s);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------

/// Convert the HTML pages stable `cargo doc` writes for one crate into a [`Snapshot`]. Pass every
/// `.html` file under `target/doc/<crate>/`; pages that are not rustdoc pages are skipped.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    html::adapt(pages)
}

mod html {
    use super::*;
    use scraper::{ElementRef, Html, Selector};
    use std::collections::{BTreeSet, HashMap};

    /// Body classes of rustdoc's item pages.
    const ITEM_KINDS: &[&str] = &[
        "struct",
        "enum",
        "union",
        "trait",
        "traitalias",
        "fn",
        "type",
        "constant",
        "static",
        "macro",
        "derive",
        "attr",
    ];
    /// Kind words rustdoc puts in the `title` of a link to an item.
    const LINK_KINDS: &[&str] = &[
        "struct",
        "enum",
        "union",
        "trait",
        "traitalias",
        "fn",
        "type",
        "constant",
        "static",
        "macro",
        "derive",
        "attr",
        "mod",
        "primitive",
    ];
    const PRIMITIVES: &[&str] = &[
        "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8",
        "u16", "u32", "u64", "u128", "usize", "never",
    ];
    const STD_CRATES: &[&str] = &["std", "core", "alloc", "proc_macro", "test"];
    /// What the rendered HTML cannot give. Recorded on the crate root as `ext["html_gaps"]`.
    const GAPS: &[&str] = &[
        "doc(hidden) items are not rendered",
        "derives appear as plain trait implementations with no derive marker",
        "trait implementations of a local trait for foreign types are only in the trait's JavaScript data",
        "cfg features appear only as the rendered portability note (ext portability)",
        "`pub use x as _` re-exports are not rendered",
    ];

    fn sel(s: &str) -> Selector {
        Selector::parse(s).expect("static selector")
    }

    fn ws(s: &str) -> String {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn has_class(e: &ElementRef, class: &str) -> bool {
        e.value()
            .attr("class")
            .is_some_and(|v| v.split_whitespace().any(|x| x == class))
    }

    fn attr_of(e: &ElementRef, name: &str) -> String {
        e.value().attr(name).unwrap_or("").to_string()
    }

    fn keep(_: &ElementRef) -> bool {
        false
    }

    fn skip_where(e: &ElementRef) -> bool {
        has_class(e, "where")
    }

    /// Elements that are page chrome inside a signature or heading: where-clauses, comments,
    /// anchors, the source link and stability badges.
    fn skip_chrome(e: &ElementRef) -> bool {
        ["where", "comment", "anchor", "rightside", "src", "since"]
            .iter()
            .any(|c| has_class(e, c))
            || e.value().name() == "button"
    }

    /// Text under `e` with the descendants `skip` names left out. Not whitespace-normalised.
    fn raw_text(e: ElementRef, skip: fn(&ElementRef) -> bool) -> String {
        let mut out = String::new();
        push_text(e, skip, &mut out);
        out
    }

    fn push_text(e: ElementRef, skip: fn(&ElementRef) -> bool, out: &mut String) {
        for child in e.children() {
            if let Some(t) = child.value().as_text() {
                out.push_str(t);
            } else if let Some(c) = ElementRef::wrap(child)
                && !skip(&c)
            {
                push_text(c, skip, out);
            }
        }
    }

    /// The first `.where` block under `e`, as text.
    fn where_of(e: ElementRef) -> String {
        e.select(&sel(".where"))
            .next()
            .map(|w| ws(&raw_text(w, keep)))
            .unwrap_or_default()
    }

    /// True when `e` sits inside a member section (anything but the page's main section).
    fn in_member(e: ElementRef) -> bool {
        e.ancestors()
            .filter_map(ElementRef::wrap)
            .any(|a| a.value().name() == "section" && a.value().attr("id") != Some("main-content"))
    }

    /// The first match of `selector` that belongs to the item itself, not to a member.
    fn item_level<'a>(doc: &'a Html, selector: &str) -> Option<ElementRef<'a>> {
        doc.select(&sel(selector)).find(|e| !in_member(*e))
    }

    /// The docblock that follows a member (or a field). Members in a `<details>` have their
    /// docblock after the `<summary>` that wraps them.
    fn docs_of(e: ElementRef) -> Option<String> {
        let anchor = match e.parent().and_then(ElementRef::wrap) {
            Some(p) if p.value().name() == "summary" => p,
            _ => e,
        };
        let next = anchor.next_siblings().find_map(ElementRef::wrap)?;
        has_class(&next, "docblock").then(|| ws(&raw_text(next, keep)))
    }

    /// Deprecation badge of a member, if the member carries one.
    fn dep_of(e: ElementRef) -> Option<Deprecation> {
        e.select(&sel(".stab.deprecated"))
            .next()
            .map(|d| deprecation(&ws(&raw_text(d, keep))))
    }

    /// `Deprecated since 1.2.0: use x` or `Deprecated: x`.
    fn deprecation(text: &str) -> Deprecation {
        let rest = text.trim_start_matches("Deprecated").trim_start();
        let (since, message) = match rest.strip_prefix("since ") {
            Some(r) => match r.split_once(':') {
                Some((s, m)) => (Some(s.trim().to_string()), non_empty(m)),
                None => (Some(r.trim().to_string()), None),
            },
            None => (None, non_empty(rest.strip_prefix(':').unwrap_or(""))),
        };
        Deprecation {
            message,
            since,
            for_removal: false,
        }
    }

    fn non_empty(s: &str) -> Option<String> {
        let t = s.trim();
        (!t.is_empty()).then(|| t.to_string())
    }

    /// Anchors that name a documented item: text to (origin, path). Built per page so a type name
    /// in a signature resolves to the item it links to.
    fn names_of(doc: &Html, krate: &str) -> HashMap<String, (Origin, Option<String>)> {
        let mut m = HashMap::new();
        for a in doc.select(&sel("a[title]")) {
            let title = attr_of(&a, "title");
            let Some((kind, path)) = title.split_once(' ') else {
                continue;
            };
            if !LINK_KINDS.contains(&kind) {
                continue;
            }
            let text = ws(&raw_text(a, keep));
            if text.is_empty() || m.contains_key(&text) {
                continue;
            }
            let (origin, target) = origin_of_path(path, krate);
            m.insert(text, (origin, target));
        }
        m
    }

    fn origin_of_path(path: &str, krate: &str) -> (Origin, Option<String>) {
        let first = path.split("::").next().unwrap_or(path);
        if first == krate {
            (Origin::Internal, Some(path.to_string()))
        } else if STD_CRATES.contains(&first) {
            (Origin::Builtin, Some(path.to_string()))
        } else {
            (Origin::External, Some(path.to_string()))
        }
    }

    #[derive(Clone)]
    struct Scope<'a> {
        krate: &'a str,
        names: &'a HashMap<String, (Origin, Option<String>)>,
        /// Generic parameters in scope (type, lifetime and const names).
        params: Vec<String>,
        self_id: Option<String>,
    }

    impl<'a> Scope<'a> {
        fn with(&self, extra: &[String]) -> Scope<'a> {
            let mut s = self.clone();
            s.params.extend(extra.iter().cloned());
            s
        }
    }

    /// Symbols and gaps collected for the whole input.
    #[derive(Default)]
    struct Acc {
        symbols: Vec<Symbol>,
        unresolved: Vec<Unresolved>,
        /// (documented target id, public path it is re-exported as).
        reexports: Vec<(String, String)>,
    }

    impl Acc {
        fn gap(&mut self, symbol: &str, reason: &str) {
            self.unresolved.push(Unresolved {
                symbol: Some(symbol.to_string()),
                reason: reason.to_string(),
            });
        }
    }

    /// One parsed rustdoc page.
    struct Page {
        doc: Html,
        /// `mod` for modules and the crate root, else rustdoc's item kind (`struct`, `fn`, ...).
        kind: String,
        is_crate: bool,
        /// The module path of a module page, or of the module that holds an item.
        module: String,
        /// The item's name (for a module page, its last path segment).
        name: String,
        /// The rustdoc version, from the `rustdoc-vars` meta tag.
        version: Option<String>,
    }

    impl Page {
        fn parse(src: &str) -> Option<Page> {
            let doc = Html::parse_document(src);
            let generator = doc.select(&sel("meta[name=generator]")).next()?;
            if generator.value().attr("content") != Some("rustdoc") {
                return None;
            }
            let body = doc.select(&sel("body")).next()?;
            let classes: Vec<String> = body
                .value()
                .attr("class")
                .unwrap_or("")
                .split_whitespace()
                .map(str::to_string)
                .collect();
            let is_crate = classes.iter().any(|c| c == "crate");
            let kind = classes
                .iter()
                .find(|c| c.as_str() != "rustdoc" && c.as_str() != "crate")?
                .clone();
            let title_el = doc.select(&sel("title")).next()?;
            let title = ws(&raw_text(title_el, keep));
            let title = title.strip_suffix(" - Rust").unwrap_or(&title).to_string();
            let version = doc
                .select(&sel("meta[name=rustdoc-vars]"))
                .next()
                .map(|m| attr_of(&m, "data-rustdoc-version"))
                .and_then(|v| v.split_whitespace().next().map(str::to_string));
            let (name, module) = if kind == "mod" {
                if title.contains(' ') {
                    return None;
                }
                let name = title.rsplit("::").next().unwrap_or(&title).to_string();
                (name, title)
            } else {
                // Item titles read `Name in module::path - Rust`.
                let (name, module) = title.split_once(" in ")?;
                (name.trim().to_string(), module.trim().to_string())
            };
            Some(Page {
                doc,
                kind,
                is_crate,
                module,
                name,
                version,
            })
        }
    }

    pub fn adapt(pages: &[&str]) -> Result<Snapshot> {
        let parsed: Vec<Page> = pages.iter().filter_map(|p| Page::parse(p)).collect();
        if parsed.is_empty() {
            bail!(
                "rust: no rustdoc HTML pages in the input (pass the .html files `cargo doc` writes)"
            );
        }
        let root = parsed
            .iter()
            .find(|p| p.is_crate)
            .context("rust: no crate root page (index.html) among the pages")?;
        let krate = root.module.clone();
        let version = root.version.clone();
        let mut acc = Acc::default();
        for p in &parsed {
            if p.kind == "mod" {
                module(p, &mut acc, &krate);
            } else if ITEM_KINDS.contains(&p.kind.as_str()) {
                item(p, &mut acc, &krate);
            }
        }
        let mut symbols = std::mem::take(&mut acc.symbols);
        let mut unresolved = std::mem::take(&mut acc.unresolved);
        for (target, export) in std::mem::take(&mut acc.reexports) {
            match symbols.iter_mut().find(|s| s.id == target) {
                Some(s) => {
                    if export != target {
                        let list = s
                            .ext
                            .entry("reexported_as".into())
                            .or_insert_with(|| json!([]));
                        if let Some(a) = list.as_array_mut() {
                            a.push(json!(export));
                        }
                    }
                }
                None => unresolved.push(Unresolved {
                    symbol: Some(export),
                    reason: format!("re-export of `{target}`, which has no documented page"),
                }),
            }
        }
        symbols.sort_by(|a, b| a.id.cmp(&b.id));
        // Two items of different kinds can share a path (a macro and a struct); the later one
        // takes a `#kind` suffix, as the JSON path does.
        let mut seen = BTreeSet::new();
        for s in symbols.iter_mut() {
            if !seen.insert(s.id.clone()) {
                s.id = format!("{}#{}", s.id, format!("{:?}", s.kind).to_lowercase());
                seen.insert(s.id.clone());
            }
        }
        unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
        unresolved.dedup_by(|a, b| a.symbol == b.symbol && a.reason == b.reason);
        Ok(Snapshot {
            schema_version: SCHEMA_VERSION,
            language: "rust".into(),
            package: krate,
            source: SourceInfo {
                tool: "rustdoc-html".into(),
                tool_version: version,
                format_version: None,
            },
            symbols,
            unresolved,
        })
    }

    fn module(page: &Page, acc: &mut Acc, krate: &str) {
        let doc = &page.doc;
        let path = page.module.clone();
        let is_root = path == krate;
        let mut sym = Symbol::new(path.clone(), Kind::Package, page.name.clone());
        sym.visibility = Visibility::Public;
        sym.parent = if is_root {
            None
        } else {
            path.rsplit_once("::").map(|(p, _)| p.to_string())
        };
        sym.ext.insert(
            "rust_kind".into(),
            json!(if is_root { "crate" } else { "module" }),
        );
        sym.docs = doc
            .select(&sel("details.top-doc .docblock"))
            .next()
            .map(|d| ws(&raw_text(d, keep)));
        if is_root {
            if let Some(v) = doc.select(&sel(".sidebar-crate .version")).next() {
                sym.ext
                    .insert("crate_version".into(), json!(ws(&raw_text(v, keep))));
            }
            sym.ext.insert("html_gaps".into(), json!(GAPS));
        }
        for dt in doc.select(&sel("dl.reexports > dt")) {
            let spec = ws(&raw_text(dt, keep));
            let spec = spec
                .trim_start_matches("pub ")
                .trim_start_matches("use ")
                .trim_end_matches(';')
                .trim()
                .to_string();
            if spec.ends_with('*') {
                continue;
            }
            let (src, alias) = match spec.split_once(" as ") {
                Some((s, a)) => (s.trim().to_string(), Some(a.trim().to_string())),
                None => (spec.clone(), None),
            };
            let last = src.rsplit("::").next().unwrap_or(&src).to_string();
            let export_name = alias.unwrap_or(last.clone());
            let export = format!("{path}::{export_name}");
            let target = dt
                .select(&sel("a[title]"))
                .next()
                .map(|a| attr_of(&a, "title"))
                .and_then(|t| t.split_once(' ').map(|(_, p)| p.to_string()));
            match target {
                Some(t) if t.split("::").next() == Some(krate) => acc.reexports.push((t, export)),
                Some(t) => {
                    let mut s = Symbol::new(export.clone(), Kind::Other, export_name);
                    s.parent = Some(path.clone());
                    s.visibility = Visibility::Public;
                    s.ext.insert("reexport_of".into(), json!(t));
                    acc.symbols.push(s);
                }
                None => acc.gap(&export, "re-export without a link to its item"),
            }
        }
        acc.symbols.push(sym);
    }

    fn item_kind(kind: &str) -> Kind {
        match kind {
            "struct" => Kind::Struct,
            "enum" => Kind::Enum,
            "union" => Kind::Union,
            "trait" | "traitalias" => Kind::Trait,
            "type" => Kind::TypeAlias,
            "constant" => Kind::Constant,
            "static" => Kind::Variable,
            "macro" | "derive" | "attr" => Kind::Macro,
            _ => Kind::Function,
        }
    }

    fn item(page: &Page, acc: &mut Acc, krate: &str) {
        let doc = &page.doc;
        let names = names_of(doc, krate);
        let id = format!("{}::{}", page.module, page.name);
        let mut sym = Symbol::new(id.clone(), item_kind(&page.kind), page.name.clone());
        sym.parent = Some(page.module.clone());
        sym.visibility = Visibility::Public;
        sym.internal = page.name.starts_with("__");
        sym.docs = doc
            .select(&sel("details.top-doc .docblock"))
            .next()
            .map(|d| ws(&raw_text(d, keep)));
        sym.deprecated =
            item_level(doc, ".stab.deprecated").map(|d| deprecation(&ws(&raw_text(d, keep))));
        if let Some(p) = item_level(doc, ".stab.portability") {
            sym.ext
                .insert("portability".into(), json!(ws(&raw_text(p, keep))));
        }
        let decl_el = doc.select(&sel("pre.item-decl code")).next();
        let raw = decl_el.map(|e| raw_text(e, skip_where)).unwrap_or_default();
        let decl = ws(&raw);
        let wheres = decl_el.map(where_of).unwrap_or_default();
        if raw.contains("private fields") || raw.contains("fields omitted") {
            sym.ext.insert("has_stripped_fields".into(), json!(true));
        }
        for line in raw.lines().map(str::trim).filter(|l| l.starts_with("#[")) {
            let ann = line
                .trim_start_matches("#[")
                .trim_end_matches(']')
                .to_string();
            if ann == "non_exhaustive" {
                sym.modifiers.push("non_exhaustive".into());
            }
            sym.annotations.push(ann);
        }

        let mut members = Acc::default();
        let base = Scope {
            krate,
            names: &names,
            params: vec![],
            self_id: None,
        };
        match page.kind.as_str() {
            "struct" | "enum" | "union" | "trait" | "traitalias" | "type" => {
                let kw = if page.kind == "traitalias" {
                    "trait"
                } else {
                    page.kind.as_str()
                };
                let head = format!("{kw} {}", page.name);
                let rest = decl
                    .split_once(&head)
                    .map(|x| x.1)
                    .unwrap_or("")
                    .trim_start();
                let (gens, after) = leading_generics(rest);
                let after = after.trim_start();
                let sc = Scope {
                    params: gens.iter().map(|g| g.name.clone()).collect(),
                    self_id: Some(id.clone()),
                    ..base.clone()
                };
                set_generics(&mut sym, &gens, &wheres, &sc);
                match kw {
                    "struct" => {
                        let shape = if after.starts_with('{') {
                            "plain"
                        } else if after.starts_with('(') {
                            "tuple"
                        } else {
                            "unit"
                        };
                        sym.ext.insert("struct_kind".into(), json!(shape));
                        fields(doc, &sc, &id, &mut members);
                    }
                    "union" => fields(doc, &sc, &id, &mut members),
                    "enum" => variants(doc, &sc, &id, &mut members),
                    "trait" => {
                        if let Some(body) = after.strip_prefix(':') {
                            for t in split_top(body.split('{').next().unwrap_or(""), '+') {
                                sym.supertypes.push(Supertype {
                                    relation: "extends".into(),
                                    ty: type_ref(&t, &sc),
                                });
                            }
                        }
                        if decl.contains("unsafe trait") {
                            sym.modifiers.push("unsafe".into());
                        }
                        if decl.contains("auto trait") {
                            sym.modifiers.push("auto".into());
                        }
                        for m in doc.select(&sel("div.methods > section")) {
                            let provided = attr_of(&m, "id").starts_with("method.");
                            assoc(m, &sc, &id, None, provided, &mut members);
                        }
                        if let Some(d) = doc.select(&sel(".dyn-compatibility-info")).next() {
                            let t = ws(&raw_text(d, keep));
                            if t.contains("not dyn compatible") || t.contains("not object safe") {
                                sym.ext.insert("dyn_compatible".into(), json!(false));
                            } else if t.contains("dyn compatible") || t.contains("object safe") {
                                sym.ext.insert("dyn_compatible".into(), json!(true));
                            }
                        }
                    }
                    _ => {
                        if let Some(t) = after.strip_prefix('=') {
                            sym.ty = Some(type_ref(t.trim().trim_end_matches(';'), &sc));
                        }
                    }
                }
                if kw != "type" {
                    impls(doc, &sc, &id, &mut sym, &mut members);
                }
            }
            "fn" => match callable(&decl) {
                Some(c) => {
                    let sc = Scope {
                        params: c.generics.iter().map(|g| g.name.clone()).collect(),
                        ..base.clone()
                    };
                    apply_callable(&mut sym, &c, &sc);
                    set_generics(&mut sym, &c.generics, &wheres, &sc);
                }
                None => acc.gap(&id, "function signature not parsed"),
            },
            "constant" | "static" => {
                let rest = decl
                    .split_once(&format!(" {}", page.name))
                    .map(|x| x.1)
                    .unwrap_or("");
                let body = rest.trim_start().trim_start_matches(':').trim_start();
                let (ty, value) = match find_top(body, " = ") {
                    Some(i) => (
                        body[..i].trim().to_string(),
                        Some(
                            body[i + 3..]
                                .trim()
                                .trim_end_matches(';')
                                .trim()
                                .to_string(),
                        ),
                    ),
                    None => (body.trim().trim_end_matches(';').trim().to_string(), None),
                };
                if !ty.is_empty() {
                    sym.ty = Some(type_ref(&ty, &base));
                }
                sym.value = value;
                if page.kind == "static" {
                    sym.modifiers.push("static".into());
                    if decl.contains("static mut") {
                        sym.modifiers.push("mut".into());
                    }
                }
            }
            _ => {}
        }
        acc.symbols.push(sym);
        acc.symbols.append(&mut members.symbols);
        acc.unresolved.append(&mut members.unresolved);
    }

    /// Struct and union fields: `span#structfield.NAME` with the field's `name: Type` in a `code`.
    fn fields(doc: &Html, sc: &Scope, path: &str, out: &mut Acc) {
        for s in doc.select(&sel("span.structfield")) {
            let fname = attr_of(&s, "id")
                .strip_prefix("structfield.")
                .unwrap_or("")
                .to_string();
            let Some(code) = s.select(&sel("code")).next() else {
                continue;
            };
            let text = ws(&raw_text(code, skip_chrome));
            let ty = split_colon(&text).map_or(text.clone(), |(_, t)| t);
            let mut f = Symbol::new(format!("{path}.{fname}"), Kind::Field, fname);
            f.parent = Some(path.to_string());
            f.visibility = Visibility::Public;
            f.ty = Some(type_ref(&ty, sc));
            f.docs = docs_of(s);
            f.deprecated = dep_of(s);
            out.symbols.push(f);
        }
    }

    /// Enum variants (`section.variant`), their tuple fields (from the heading) and struct fields
    /// (`div.sub-variant` blocks).
    fn variants(doc: &Html, sc: &Scope, path: &str, out: &mut Acc) {
        for v in doc.select(&sel("section.variant")) {
            let vname = attr_of(&v, "id")
                .strip_prefix("variant.")
                .unwrap_or("")
                .to_string();
            let head = v
                .select(&sel("h3.code-header"))
                .next()
                .map(|h| ws(&raw_text(h, skip_chrome)))
                .unwrap_or_default();
            let id = format!("{path}::{vname}");
            let mut s = Symbol::new(id.clone(), Kind::EnumCase, vname);
            s.parent = Some(path.to_string());
            s.visibility = Visibility::Public;
            s.docs = docs_of(v);
            if let Some(i) = find_top(&head, " = ") {
                s.value = Some(head[i + 3..].trim().to_string());
            }
            if let Some(open) = head.find('(')
                && let Some(close) = matching(&head, open)
            {
                // A hidden tuple field is shown as ; it is no field, but its position is kept.
                let mut stripped = vec![];
                for (i, ty) in split_top(&head[open + 1..close], ',').iter().enumerate() {
                    if ty == "_" {
                        stripped.push(i);
                        continue;
                    }
                    let mut f = Symbol::new(format!("{id}.{i}"), Kind::Field, i.to_string());
                    f.parent = Some(id.clone());
                    f.visibility = Visibility::Public;
                    f.ty = Some(type_ref(ty, sc));
                    out.symbols.push(f);
                }
                if !stripped.is_empty() {
                    s.ext.insert("has_stripped_fields".into(), json!(true));
                    s.ext.insert("stripped_positions".into(), json!(stripped));
                }
            }
            out.symbols.push(s);
        }
        for block in doc.select(&sel("div.sub-variant")) {
            let bid = attr_of(&block, "id");
            let Some(vname) = bid
                .strip_prefix("variant.")
                .and_then(|x| x.strip_suffix(".fields"))
            else {
                continue;
            };
            let id = format!("{path}::{vname}");
            for code in block.select(&sel(".sub-variant-field code")) {
                let text = ws(&raw_text(code, skip_chrome));
                if let Some((name, ty)) = split_colon(&text) {
                    let mut f = Symbol::new(format!("{id}.{name}"), Kind::Field, name);
                    f.parent = Some(id.clone());
                    f.visibility = Visibility::Public;
                    f.ty = Some(type_ref(&ty, sc));
                    out.symbols.push(f);
                }
            }
        }
    }

    /// Inherent impls become members of the type; trait impls become supertypes (`implements`)
    /// and detail in `ext["trait_impls"]`. Auto-trait and blanket impls are listed by name in
    /// `ext["auto_traits"]` and `ext["blanket_impls"]`, the JSON path drops them.
    fn impls(doc: &Html, sc: &Scope, path: &str, sym: &mut Symbol, out: &mut Acc) {
        for sec in doc.select(&sel("#implementations-list section.impl")) {
            inherent(sec, sc, path, out);
        }
        let mut list = vec![];
        for sec in doc.select(&sel("#trait-implementations-list section.impl")) {
            trait_impl(sec, sc, sym, &mut list);
        }
        if !list.is_empty() {
            sym.ext.insert("trait_impls".into(), Value::Array(list));
        }
        let mut autos = vec![];
        for sec in doc.select(&sel("#synthetic-implementations-list section.impl")) {
            let Some(header) = header_of(sec) else {
                continue;
            };
            let (_, rest) = impl_header(&header);
            if let Some(i) = find_top(&rest, " for ") {
                autos.push(rest[..i].trim().to_string());
            }
        }
        if !autos.is_empty() {
            sym.ext.insert("auto_traits".into(), json!(autos));
        }
        let blankets: Vec<String> = doc
            .select(&sel("#blanket-implementations-list section.impl"))
            .filter_map(header_of)
            .collect();
        if !blankets.is_empty() {
            sym.ext.insert("blanket_impls".into(), json!(blankets));
        }
    }

    fn header_of(sec: ElementRef) -> Option<String> {
        sec.select(&sel("h3.code-header"))
            .next()
            .map(|h| ws(&raw_text(h, skip_where)))
    }

    /// Member sections of an impl. rustdoc wraps each impl in a `details` whose `.impl-items` block
    /// holds the members, so they are not descendants of the `section.impl` itself.
    fn impl_members(sec: ElementRef) -> Vec<ElementRef> {
        let members = "section.method, section.associatedtype, section.associatedconstant";
        let details = sec
            .ancestors()
            .filter_map(ElementRef::wrap)
            .find(|a| a.value().name() == "details");
        match details {
            Some(d) => d
                .select(&sel(&format!(
                    ".impl-items {}",
                    members.replace(", ", ", .impl-items ")
                )))
                .collect(),
            None => sec
                .next_siblings()
                .filter_map(ElementRef::wrap)
                .find(|a| has_class(a, "impl-items"))
                .map(|items| items.select(&sel(members)).collect())
                .unwrap_or_default(),
        }
    }

    fn inherent(sec: ElementRef, sc: &Scope, path: &str, out: &mut Acc) {
        let Some(h3) = sec.select(&sel("h3.code-header")).next() else {
            return;
        };
        let header = ws(&raw_text(h3, skip_where));
        let (igen, rest) = impl_header(&header);
        let isc = sc.with(
            &generic_list(&igen)
                .iter()
                .map(|g| g.name.clone())
                .collect::<Vec<_>>(),
        );
        let iwhere = where_of(h3);
        for m in impl_members(sec) {
            assoc(
                m,
                &isc,
                path,
                Some((rest.as_str(), igen.as_str(), iwhere.as_str())),
                false,
                out,
            );
        }
    }

    fn trait_impl(sec: ElementRef, sc: &Scope, sym: &mut Symbol, list: &mut Vec<Value>) {
        let Some(h3) = sec.select(&sel("h3.code-header")).next() else {
            return;
        };
        let header = ws(&raw_text(h3, skip_where));
        let (igen, rest) = impl_header(&header);
        let negative = rest.starts_with('!');
        let rest = rest.trim_start_matches('!').trim_start();
        let Some(i) = find_top(rest, " for ") else {
            return;
        };
        let trait_text = rest[..i].trim().to_string();
        let isc = sc.with(
            &generic_list(&igen)
                .iter()
                .map(|g| g.name.clone())
                .collect::<Vec<_>>(),
        );
        sym.supertypes.push(Supertype {
            relation: if negative {
                "not_implements".into()
            } else {
                "implements".into()
            },
            ty: type_ref(&trait_text, &isc),
        });
        let items: Vec<String> = impl_members(sec)
            .into_iter()
            .map(|m| {
                attr_of(&m, "id")
                    .split_once('.')
                    .map_or(String::new(), |x| x.1.to_string())
            })
            .collect();
        list.push(json!({
            "trait": trait_text,
            "generics": igen,
            "where": where_of(h3),
            "items": items,
        }));
    }

    /// An associated item (method, function, type or constant) of an impl or a trait. `ext` is
    /// the impl's `(for, generics, where)` for impl members; `provided` marks a trait's default.
    fn assoc(
        m: ElementRef,
        sc: &Scope,
        path: &str,
        ext: Option<(&str, &str, &str)>,
        provided: bool,
        out: &mut Acc,
    ) {
        let mid = attr_of(&m, "id");
        let name_part = mid
            .split_once('.')
            .map_or(mid.as_str(), |x| x.1)
            .to_string();
        let Some(h4) = m.select(&sel("h4.code-header")).next() else {
            return;
        };
        let text = ws(&raw_text(h4, skip_where));
        let wheres = where_of(h4);
        let owner = format!("{path}::{name_part}");
        let mut s = if mid.starts_with("associatedtype.") {
            let body = text
                .trim_start_matches("type ")
                .trim_end_matches(';')
                .trim();
            let name = ident(body);
            let after = body[name.len()..].trim_start();
            let mut s = Symbol::new(format!("{path}::{name}"), Kind::TypeAlias, name);
            if let Some(b) = after.strip_prefix(':') {
                s.ext
                    .insert("assoc_bounds".into(), json!(split_top(b, '+')));
            } else if let Some(t) = after.strip_prefix('=') {
                s.ty = Some(type_ref(t.trim(), sc));
            }
            s
        } else if mid.starts_with("associatedconstant.") {
            let body = text
                .trim_start_matches("const ")
                .trim_end_matches(';')
                .trim();
            let name = ident(body);
            let after = body[name.len()..].trim_start();
            let rest = after.strip_prefix(':').unwrap_or(after).trim();
            let (ty, value) = match find_top(rest, " = ") {
                Some(i) => (rest[..i].trim(), Some(rest[i + 3..].trim().to_string())),
                None => (rest, None),
            };
            let mut s = Symbol::new(format!("{path}::{name}"), Kind::Constant, name);
            if !ty.is_empty() {
                s.ty = Some(type_ref(ty, sc));
            }
            s.value = value;
            s
        } else {
            let Some(c) = callable(&text) else {
                out.gap(&owner, "member signature not parsed");
                return;
            };
            let msc = sc.with(
                &c.generics
                    .iter()
                    .map(|g| g.name.clone())
                    .collect::<Vec<_>>(),
            );
            let mut s = Symbol::new(
                format!("{path}::{}", c.name),
                Kind::Function,
                c.name.clone(),
            );
            apply_callable(&mut s, &c, &msc);
            set_generics(&mut s, &c.generics, &wheres, &msc);
            s
        };
        s.parent = Some(path.to_string());
        s.visibility = Visibility::Public;
        if provided {
            s.modifiers.push("default".into());
        }
        if let Some((for_, gens, wh)) = ext {
            s.ext.insert("impl_for".into(), json!(for_));
            if !gens.is_empty() {
                s.ext.insert("impl_generics".into(), json!(gens));
            }
            if !wh.is_empty() {
                s.ext.insert("impl_where".into(), json!(wh));
            }
        }
        s.docs = docs_of(m);
        s.deprecated = dep_of(m);
        out.symbols.push(s);
    }

    /// Sets the signature, the kind (`Method` with a receiver, else `Function`), the modifiers and
    /// the receiver in `ext["self_receiver"]`.
    fn apply_callable(sym: &mut Symbol, c: &Callable, sc: &Scope) {
        let mut params = vec![];
        let mut recv: Option<(&'static str, String)> = None;
        for p in &c.params {
            if let Some(kind) = receiver_kind(p) {
                recv = Some((kind, p.clone()));
                continue;
            }
            if p == "..." {
                params.push(Param {
                    name: "...".into(),
                    kind: ParamKind::Variadic,
                    ty: None,
                    optional: false,
                    default: None,
                });
                continue;
            }
            let (name, ty) = split_colon(p).unwrap_or_else(|| (p.clone(), String::new()));
            params.push(Param {
                name: name.trim_start_matches("mut ").to_string(),
                kind: ParamKind::Positional,
                ty: (!ty.is_empty()).then(|| type_ref(&ty, sc)),
                optional: false,
                default: None,
            });
        }
        sym.kind = if recv.is_some() {
            Kind::Method
        } else {
            Kind::Function
        };
        sym.signature = Some(Signature {
            params,
            returns: c.ret.as_deref().map(|r| type_ref(r, sc)),
            throws: vec![],
        });
        sym.modifiers.extend(c.modifiers.iter().cloned());
        if let Some((kind, text)) = recv {
            sym.ext.insert(
                "self_receiver".into(),
                json!({ "kind": kind, "text": text }),
            );
        }
    }

    fn receiver_kind(p: &str) -> Option<&'static str> {
        // `&'a self` reads as `& self` once the lifetime is dropped.
        let words: Vec<String> = p
            .split_whitespace()
            .map(|w| {
                if w.starts_with("&'") {
                    "&".to_string()
                } else {
                    w.to_string()
                }
            })
            .collect();
        let s = words.join(" ");
        match s.as_str() {
            "self" | "mut self" => Some("value"),
            "&self" | "& self" => Some("ref"),
            "&mut self" | "& mut self" => Some("ref_mut"),
            _ if s.starts_with("self:") || s.starts_with("mut self:") => Some("typed"),
            _ => None,
        }
    }

    /// Adds declared generics to `sym`. Where-clauses on a declared parameter merge into its
    /// bounds, the rest go to `ext["where"]`, and const parameter types to `ext["const_params"]`.
    fn set_generics(sym: &mut Symbol, gs: &[Generic], wheres: &str, sc: &Scope) {
        let mut consts = serde_json::Map::new();
        for g in gs {
            if let Some(ty) = &g.konst {
                consts.insert(g.name.clone(), json!(ty));
            }
            sym.type_params.push(TypeParam {
                name: g.name.clone(),
                bounds: g.bounds.iter().map(|b| type_ref(b, sc)).collect(),
                variance: None,
                default: g.default.as_deref().map(|d| type_ref(d, sc)),
            });
        }
        let mut rest = vec![];
        for (lhs, bounds) in where_pairs(wheres) {
            match sym.type_params.iter_mut().find(|t| t.name == lhs) {
                Some(tp) => {
                    for b in bounds {
                        let r = type_ref(&b, sc);
                        if !tp.bounds.iter().any(|x| x.text == r.text) {
                            tp.bounds.push(r);
                        }
                    }
                }
                None => rest.push(format!("{lhs}: {}", bounds.join(" + "))),
            }
        }
        if !consts.is_empty() {
            sym.ext.insert("const_params".into(), Value::Object(consts));
        }
        if !rest.is_empty() {
            sym.ext.insert("where".into(), json!(rest));
        }
    }

    fn where_pairs(wheres: &str) -> Vec<(String, Vec<String>)> {
        let t = wheres.trim();
        let body = t.strip_prefix("where").unwrap_or(t);
        split_top(body, ',')
            .iter()
            .filter_map(|p| {
                let (lhs, rhs) = split_colon(p)?;
                Some((lhs, split_top(&rhs, '+')))
            })
            .collect()
    }

    struct Generic {
        name: String,
        bounds: Vec<String>,
        default: Option<String>,
        /// Type of a const parameter.
        konst: Option<String>,
    }

    fn generic_list(inner: &str) -> Vec<Generic> {
        split_top(inner, ',')
            .iter()
            .map(|p| {
                if let Some(rest) = p.strip_prefix("const ") {
                    let (name, ty) = split_colon(rest)
                        .unwrap_or_else(|| (rest.trim().to_string(), String::new()));
                    let ty = ty.split(" = ").next().unwrap_or("").to_string();
                    Generic {
                        name,
                        bounds: vec![],
                        default: None,
                        konst: Some(ty),
                    }
                } else if p.starts_with('\'') {
                    let name = p
                        .split(|c: char| c == ':' || c.is_whitespace())
                        .next()
                        .unwrap_or("")
                        .to_string();
                    Generic {
                        name,
                        bounds: vec![],
                        default: None,
                        konst: None,
                    }
                } else {
                    let (head, default) = match find_top(p, " = ") {
                        Some(i) => (p[..i].to_string(), Some(p[i + 3..].trim().to_string())),
                        None => (p.clone(), None),
                    };
                    let (name, bounds) = match split_colon(&head) {
                        Some((n, b)) => (n, split_top(&b, '+')),
                        None => (head.trim().to_string(), vec![]),
                    };
                    Generic {
                        name,
                        bounds,
                        default,
                        konst: None,
                    }
                }
            })
            .collect()
    }

    /// The `<...>` after an item name, and what follows it.
    fn leading_generics(s: &str) -> (Vec<Generic>, &str) {
        let s = s.trim_start();
        if !s.starts_with('<') {
            return (vec![], s);
        }
        match matching(s, 0) {
            Some(close) => (generic_list(&s[1..close]), &s[close + 1..]),
            None => (vec![], s),
        }
    }

    /// `(for, generics, where)` of an impl header: `impl<T> Clone for Pt<T>` gives the generics
    /// `T` and the rest `Clone for Pt<T>`.
    fn impl_header(t: &str) -> (String, String) {
        let s = t
            .trim()
            .strip_prefix("impl")
            .unwrap_or(t.trim())
            .trim_start();
        if s.starts_with('<')
            && let Some(close) = matching(s, 0)
        {
            return (s[1..close].to_string(), s[close + 1..].trim().to_string());
        }
        (String::new(), s.to_string())
    }

    struct Callable {
        modifiers: Vec<String>,
        name: String,
        generics: Vec<Generic>,
        params: Vec<String>,
        ret: Option<String>,
    }

    /// A function declaration or a method heading, with `pub`, `fn` and the rest parsed out.
    fn callable(decl: &str) -> Option<Callable> {
        let t = ws(decl);
        let (head, rest) = match t.strip_prefix("fn ") {
            Some(r) => ("", r),
            None => t.split_once(" fn ")?,
        };
        let mut modifiers = vec![];
        let mut words = head.split_whitespace();
        while let Some(w) = words.next() {
            match w {
                "const" | "async" | "unsafe" | "default" => modifiers.push(w.to_string()),
                "extern" => {
                    let abi = words.next().unwrap_or("\"C\"");
                    modifiers.push(format!("extern {abi}"));
                }
                _ => {}
            }
        }
        let name_len = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let name = rest[..name_len].to_string();
        let (generics, after) = leading_generics(&rest[name_len..]);
        let after = after.trim_start();
        if !after.starts_with('(') {
            return None;
        }
        let close = matching(after, 0)?;
        let params = split_top(&after[1..close], ',');
        let tail = after[close + 1..].trim_start();
        let ret = tail
            .strip_prefix("->")
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty());
        Some(Callable {
            modifiers,
            name,
            generics,
            params,
            ret,
        })
    }

    /// `pat: Type` in a parameter list, split at the first single colon.
    fn split_colon(s: &str) -> Option<(String, String)> {
        let b = s.as_bytes();
        let mut depth = 0i32;
        for i in 0..b.len() {
            match b[i] {
                b'(' | b'[' | b'<' => depth += 1,
                b')' | b']' => depth -= 1,
                b'>' if i == 0 || b[i - 1] != b'-' => depth -= 1,
                b':' if depth == 0
                    && b.get(i + 1) != Some(&b':')
                    && (i == 0 || b[i - 1] != b':') =>
                {
                    return Some((s[..i].trim().to_string(), s[i + 1..].trim().to_string()));
                }
                _ => {}
            }
        }
        None
    }

    /// Index of the bracket that closes the one at `open`. A `->` is not a closing bracket.
    fn matching(s: &str, open: usize) -> Option<usize> {
        let b = s.as_bytes();
        let mut depth = 0i32;
        for (i, &c) in b.iter().enumerate().skip(open) {
            match c {
                b'(' | b'[' | b'<' => depth += 1,
                b')' | b']' => depth -= 1,
                b'>' if i == 0 || b[i - 1] != b'-' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return Some(i);
            }
        }
        None
    }

    /// Byte index of `pat` where no bracket is open.
    fn find_top(s: &str, pat: &str) -> Option<usize> {
        let b = s.as_bytes();
        let p = pat.as_bytes();
        let mut depth = 0i32;
        for i in 0..b.len() {
            match b[i] {
                b'(' | b'[' | b'<' => depth += 1,
                b')' | b']' => depth -= 1,
                b'>' if i == 0 || b[i - 1] != b'-' => depth -= 1,
                _ => {}
            }
            if depth == 0 && b[i..].starts_with(p) {
                return Some(i);
            }
        }
        None
    }

    /// Splits at `sep` where no bracket is open.
    fn split_top(s: &str, sep: char) -> Vec<String> {
        let mut out = vec![];
        let mut depth = 0i32;
        let mut cur = String::new();
        let mut prev = ' ';
        for c in s.chars() {
            match c {
                '(' | '[' | '<' => depth += 1,
                ')' | ']' => depth -= 1,
                '>' if prev != '-' => depth -= 1,
                _ => {}
            }
            if c == sep && depth == 0 {
                out.push(cur.trim().to_string());
                cur.clear();
            } else {
                cur.push(c);
            }
            prev = c;
        }
        out.push(cur.trim().to_string());
        out.retain(|x| !x.is_empty());
        out
    }

    fn ident(s: &str) -> String {
        s.chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect()
    }

    /// The type as a [`TypeRef`]. Origin and target come from the page's links when it has one,
    /// and from the primitive and generic names otherwise.
    fn type_ref(text: &str, sc: &Scope) -> TypeRef {
        let t = ws(text);
        let (origin, target) = head(&t, sc);
        let args = generic_args(&t).iter().map(|a| type_ref(a, sc)).collect();
        TypeRef {
            text: t,
            origin,
            target,
            args,
            nullable: None,
        }
    }

    /// `t` without the reference, pointer and qualifier words in front of its head type.
    fn strip_qualifiers(mut t: &str) -> &str {
        loop {
            let before = t;
            t = t.trim_start();
            if let Some(r) = t.strip_prefix('&').or_else(|| t.strip_prefix('*')) {
                t = r;
            } else if t.starts_with('\'') {
                t = t.split_once(' ').map_or("", |x| x.1);
            }
            for kw in ["mut ", "dyn ", "impl ", "const ", "unsafe "] {
                if let Some(r) = t.strip_prefix(kw) {
                    t = r;
                    break;
                }
            }
            if t == before {
                return t;
            }
        }
    }

    fn head(t: &str, sc: &Scope) -> (Origin, Option<String>) {
        let s = strip_qualifiers(t);
        if s.starts_with('(')
            || s.starts_with('[')
            || s.starts_with('!')
            || s.starts_with("fn(")
            || s.starts_with("fn ")
        {
            return (Origin::Builtin, None);
        }
        let name = ident_path(s);
        if name.is_empty() {
            return (Origin::Unknown, None);
        }
        if name == "Self" {
            return (Origin::Internal, sc.self_id.clone());
        }
        if name.contains("::") {
            return origin_of_path(&name, sc.krate);
        }
        if sc.params.iter().any(|p| *p == name) {
            return (Origin::TypeParam, None);
        }
        if PRIMITIVES.contains(&name.as_str()) {
            return (Origin::Builtin, None);
        }
        match sc.names.get(&name) {
            Some((o, t)) => (*o, t.clone()),
            None => (Origin::Unknown, None),
        }
    }

    /// The leading path (`a::b::C`) of a type.
    fn ident_path(s: &str) -> String {
        s.chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
            .collect()
    }

    /// Generic arguments of a type (`Option<Box<T>>` gives `Box<T>`), lifetimes dropped. A tuple
    /// gives its elements and an array its element type.
    fn generic_args(t: &str) -> Vec<String> {
        let s = strip_qualifiers(t);
        let (open, parts_of_array) = if s.starts_with('(') {
            (0, false)
        } else if s.starts_with('[') {
            (0, true)
        } else {
            let n = ident_path(s).len();
            if !s[n..].starts_with('<') {
                return vec![];
            }
            (n, false)
        };
        let Some(close) = matching(s, open) else {
            return vec![];
        };
        let inner = &s[open + 1..close];
        let parts = if parts_of_array {
            split_top(inner, ';').into_iter().take(1).collect()
        } else {
            split_top(inner, ',')
        };
        parts.into_iter().filter(|p| !p.starts_with('\'')).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../../languages/rust/fixtures/samples/sample_api.json");

    fn snap() -> Snapshot {
        adapt(SAMPLE).expect("sample adapts")
    }

    fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing symbol {id}"))
    }

    #[test]
    fn target_dump_spans_and_unstored_items_are_kept_in_ext() {
        let s = snap();
        let root = get(&s, "sample_api");
        let raw: Value = serde_json::from_str(SAMPLE).unwrap();
        assert_eq!(root.ext["rustdoc_target"], raw["target"]);
        assert_eq!(root.ext["rustdoc_paths"], raw["paths"]);
        let point = get(&s, "sample_api::MAX");
        assert!(point.ext["rustdoc_item"]["span"]["filename"].is_string());
        assert!(
            !root.ext["rustdoc_index_unstored"]
                .as_object()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn counts_and_header() {
        let s = snap();
        assert_eq!(s.language, "rust");
        assert_eq!(s.package, "sample_api");
        assert_eq!(s.source.format_version.as_deref(), Some("61"));
        assert_eq!(s.symbols.len(), 36);
        let count = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
        assert_eq!(count(Kind::Package), 2);
        assert_eq!(count(Kind::Struct), 2);
        assert_eq!(count(Kind::Enum), 2);
        assert_eq!(count(Kind::EnumCase), 5);
        assert_eq!(count(Kind::Trait), 1);
        assert_eq!(count(Kind::Method), 5);
        assert_eq!(count(Kind::Macro), 1);
        assert!(s.symbols.windows(2).all(|w| w[0].id < w[1].id));
        // No rustdoc ids, no blanket/synthetic impls, no foreign items.
        assert!(s.symbols.iter().all(|x| x.kind != Kind::Extension));
        assert!(s.symbols.iter().all(|x| x.id.starts_with("sample_api")));
    }

    #[test]
    fn deterministic() {
        assert_eq!(snap(), snap());
    }

    #[test]
    fn struct_with_generics_and_impls() {
        let s = snap();
        let p = get(&s, "sample_api::shapes::Point");
        assert_eq!(p.kind, Kind::Struct);
        assert_eq!(p.parent.as_deref(), Some("sample_api::shapes"));
        assert_eq!(p.visibility, Visibility::Public);
        assert_eq!(p.docs.as_deref(), Some("A point."));
        assert_eq!(p.type_params.len(), 1);
        let t = &p.type_params[0];
        assert_eq!(t.name, "T");
        assert_eq!(t.bounds.len(), 1);
        assert_eq!(t.bounds[0].text, "Copy");
        assert_eq!(t.bounds[0].origin, Origin::Builtin);
        assert_eq!(t.bounds[0].target.as_deref(), Some("core::marker::Copy"));
        assert_eq!(t.default.as_ref().unwrap().text, "f64");
        let rels: Vec<(&str, &str)> = p
            .supertypes
            .iter()
            .map(|x| (x.relation.as_str(), x.ty.text.as_str()))
            .collect();
        assert_eq!(
            rels,
            vec![
                ("implements", "Clone"),
                ("implements", "Debug"),
                ("implements", "PartialEq"),
                ("implements", "StructuralPartialEq"),
            ]
        );
        assert_eq!(p.ext["has_stripped_fields"], json!(true));
        assert_eq!(p.ext["fields"], json!(["x", "z"]));
        let impls = p.ext["trait_impls"].as_array().unwrap();
        assert_eq!(impls.len(), 4);
        let clone = impls.iter().find(|i| i["trait"] == "Clone").unwrap();
        assert_eq!(clone["derived"], json!(true));
        assert_eq!(clone["generics"], json!("<T: clone::Clone + Copy>"));
        assert_eq!(
            p.ext["reexported_as"],
            json!(["sample_api::P", "sample_api::Point"])
        );
        let z = get(&s, "sample_api::shapes::Point.z");
        assert_eq!(z.kind, Kind::Field);
        let zt = z.ty.as_ref().unwrap();
        assert_eq!(zt.text, "Option<T>");
        assert_eq!(zt.nullable, Some(true));
        assert_eq!(zt.args[0].text, "T");
        assert!(
            s.symbols
                .iter()
                .all(|x| x.id != "sample_api::shapes::Point.y")
        );
    }

    #[test]
    fn methods_with_where_and_deprecation() {
        let s = snap();
        let old = get(&s, "sample_api::shapes::Point::old");
        assert_eq!(old.kind, Kind::Method);
        assert_eq!(old.parent.as_deref(), Some("sample_api::shapes::Point"));
        assert_eq!(old.type_params.len(), 1);
        let bounds: Vec<&str> = old.type_params[0]
            .bounds
            .iter()
            .map(|b| b.text.as_str())
            .collect();
        assert_eq!(bounds, ["Clone", "Default"]);
        let sig = old.signature.as_ref().unwrap();
        assert_eq!(sig.params.len(), 1);
        assert_eq!(sig.params[0].name, "_u");
        assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "U");
        assert_eq!(sig.returns.as_ref().unwrap().text, "U");
        assert_eq!(
            old.ext["self_receiver"],
            json!({"kind": "ref", "text": "&self"})
        );
        assert_eq!(old.ext["impl_generics"], json!("<T: Copy>"));
        assert_eq!(old.ext["impl_for"], json!("Point<T>"));
        let d = old.deprecated.as_ref().unwrap();
        assert_eq!(d.since.as_deref(), Some("0.1.0"));
        assert_eq!(d.message.as_deref(), Some("use new"));
        assert!(!d.for_removal);

        let fetch = get(&s, "sample_api::shapes::Point::fetch");
        assert_eq!(fetch.modifiers, ["async"]);
        assert_eq!(fetch.ext["self_receiver"]["kind"], json!("ref_mut"));
        assert_eq!(
            fetch
                .signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .text,
            "Result<(), String>"
        );
        assert_eq!(
            get(&s, "sample_api::shapes::Point::raw").modifiers,
            ["unsafe"]
        );
        let new = get(&s, "sample_api::shapes::Point::new");
        assert_eq!(new.kind, Kind::Function);
        assert!(!new.ext.contains_key("self_receiver"));
        let c = get(&s, "sample_api::shapes::Point::ORIGIN_NAME");
        assert_eq!(c.kind, Kind::Constant);
        assert_eq!(c.value.as_deref(), Some("\"o\""));
    }

    #[test]
    fn free_function_with_everything() {
        let s = snap();
        let g = get(&s, "sample_api::generic");
        let names: Vec<&str> = g.type_params.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["'a", "T", "N"]);
        assert_eq!(g.type_params[1].bounds[0].text, "'a");
        assert_eq!(g.ext["const_params"], json!({"N": "usize"}));
        let sig = g.signature.as_ref().unwrap();
        assert_eq!(sig.params[0].name, "a");
        assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "&'a [T; N]");
        assert_eq!(
            sig.params[1].ty.as_ref().unwrap().text,
            "impl Fn(&T) -> bool"
        );
        assert_eq!(
            sig.returns.as_ref().unwrap().text,
            "Box<dyn Iterator<Item = &'a T> + 'a>"
        );
    }

    #[test]
    fn trait_with_supertrait_and_members() {
        let s = snap();
        let t = get(&s, "sample_api::Shape");
        assert_eq!(t.kind, Kind::Trait);
        assert_eq!(t.supertypes.len(), 1);
        assert_eq!(t.supertypes[0].relation, "extends");
        assert_eq!(t.supertypes[0].ty.text, "Debug");
        assert_eq!(t.ext["dyn_compatible"], json!(false));
        let area = get(&s, "sample_api::Shape::area");
        assert!(area.modifiers.is_empty());
        let name = get(&s, "sample_api::Shape::name");
        assert_eq!(name.modifiers, ["default"]);
        let n = get(&s, "sample_api::Shape::N");
        assert_eq!(n.value.as_deref(), Some("3"));
        assert_eq!(n.ty.as_ref().unwrap().text, "usize");
        let out = get(&s, "sample_api::Shape::Out");
        assert_eq!(out.kind, Kind::TypeAlias);
        assert!(out.ty.is_none());
        // Trait impl on a local type is recorded on the type.
        let tuple = get(&s, "sample_api::shapes::Tuple");
        assert!(
            tuple
                .supertypes
                .iter()
                .any(|x| x.ty.text == "Shape" && x.relation == "implements")
        );
        let imp = tuple.ext["trait_impls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["trait"] == "Shape")
            .unwrap();
        assert_eq!(imp["assoc"], json!({"Out": "()"}));
        assert_eq!(imp["methods"], json!(["area"]));
        assert_eq!(tuple.ext["stripped_positions"], json!([1]));
    }

    #[test]
    fn reexport_paths_resolved() {
        let s = snap();
        // `pub use shapes::*` and `pub use shapes::Point as P` do not create new symbols.
        assert!(
            s.symbols
                .iter()
                .all(|x| x.id != "sample_api::P" && x.id != "sample_api::Point")
        );
        let kind = get(&s, "sample_api::shapes::Kind");
        assert_eq!(kind.ext["reexported_as"], json!(["sample_api::Kind"]));
        assert_eq!(
            get(&s, "sample_api::shapes").parent.as_deref(),
            Some("sample_api")
        );
        // Items reached only through a macro at the root keep root paths.
        assert_eq!(get(&s, "sample_api::from_macro").kind, Kind::Function);
        assert_eq!(get(&s, "sample_api::mk!").kind, Kind::Macro);
    }

    #[test]
    fn non_exhaustive_repr_and_values() {
        let s = snap();
        let k = get(&s, "sample_api::shapes::Kind");
        assert!(k.modifiers.contains(&"non_exhaustive".to_string()));
        assert_eq!(k.annotations, ["non_exhaustive"]);
        assert_eq!(k.ext["variants"], json!(["A", "B", "C"]));
        assert_eq!(
            get(&s, "sample_api::shapes::Kind::B").ext["variant_kind"],
            json!("tuple")
        );
        let f = get(&s, "sample_api::shapes::Kind::C.v");
        assert_eq!(f.ty.as_ref().unwrap().text, "i32");
        let r = get(&s, "sample_api::Repr");
        assert_eq!(r.annotations, ["repr(u8)"]);
        assert_eq!(get(&s, "sample_api::Repr::X").value.as_deref(), Some("1"));
        assert_eq!(get(&s, "sample_api::Repr::Y").value.as_deref(), Some("2"));
        let max = get(&s, "sample_api::MAX");
        assert_eq!(max.value.as_deref(), Some("10u32"));
        assert_eq!(max.ty.as_ref().unwrap().text, "u32");
        let name = get(&s, "sample_api::NAME");
        assert_eq!(name.kind, Kind::Variable);
        assert_eq!(name.modifiers, ["static"]);
        assert_eq!(name.value.as_deref(), Some("\"n\""));
        let alias = get(&s, "sample_api::Alias");
        assert_eq!(alias.kind, Kind::TypeAlias);
        assert_eq!(alias.ty.as_ref().unwrap().text, "Vec<T>");
        assert_eq!(alias.ty.as_ref().unwrap().origin, Origin::Builtin);
        let u = get(&s, "sample_api::U");
        assert_eq!(u.kind, Kind::Union);
        assert_eq!(get(&s, "sample_api::U.b").ty.as_ref().unwrap().text, "f32");
    }

    #[test]
    fn unreachable_and_hidden_items() {
        let s = snap();
        assert!(
            s.symbols
                .iter()
                .all(|x| !x.id.contains("hidden") && !x.id.contains("Hidden"))
        );
        assert!(s.symbols.iter().all(|x| !x.id.contains("extra_only")));
        assert!(
            s.unresolved
                .iter()
                .any(|u| u.reason.contains("`Hidden`") && u.reason.contains("not reachable"))
        );
        let leaks = get(&s, "sample_api::leaks");
        let ret = leaks.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.text, "private::Hidden");
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target, None);
    }

    /// Every type reference of a symbol, nested type arguments included.
    fn all_refs(s: &Symbol) -> Vec<&TypeRef> {
        let mut roots: Vec<&TypeRef> = s.ty.iter().collect();
        roots.extend(
            s.type_params
                .iter()
                .flat_map(|p| p.bounds.iter().chain(p.default.iter())),
        );
        roots.extend(s.supertypes.iter().map(|x| &x.ty));
        if let Some(sig) = &s.signature {
            roots.extend(sig.params.iter().filter_map(|p| p.ty.as_ref()));
            roots.extend(sig.returns.iter());
        }
        let mut out = vec![];
        while let Some(t) = roots.pop() {
            out.push(t);
            roots.extend(t.args.iter());
        }
        out
    }

    #[test]
    fn generic_parameter_references_are_type_param() {
        let s = snap();
        let mut seen = 0;
        for sym in &s.symbols {
            for t in all_refs(sym) {
                if matches!(t.text.as_str(), "T" | "U") {
                    seen += 1;
                    assert_eq!(t.origin, Origin::TypeParam, "{} in {}", t.text, sym.id);
                    assert_eq!(t.target, None);
                }
            }
        }
        assert!(seen >= 5, "only {seen} parameter references");
        let alias = get(&s, "sample_api::Alias");
        assert_eq!(alias.ty.as_ref().unwrap().args[0].origin, Origin::TypeParam);
    }

    fn find_path_id(v: &Value, path: &str) -> Option<u64> {
        match v {
            Value::Object(o) => o
                .get("resolved_path")
                .filter(|r| r["path"] == json!(path))
                .and_then(|r| r["id"].as_u64())
                .or_else(|| o.values().find_map(|x| find_path_id(x, path))),
            Value::Array(a) => a.iter().find_map(|x| find_path_id(x, path)),
            _ => None,
        }
    }

    fn rename_path(v: &mut Value, id: u64, path: &str) {
        match v {
            Value::Object(o) => {
                if let Some(r) = o.get_mut("resolved_path")
                    && r["id"].as_u64() == Some(id)
                {
                    r["path"] = json!(path);
                }
                o.values_mut().for_each(|x| rename_path(x, id, path));
            }
            Value::Array(a) => a.iter_mut().for_each(|x| rename_path(x, id, path)),
            _ => {}
        }
    }

    /// The sample with `private::Hidden` dropped from `paths` (and from `index` when asked),
    /// optionally with the path as written in the signature replaced.
    fn hidden_without_paths(also_index: bool, written: Option<&str>) -> Snapshot {
        let mut raw: Value = serde_json::from_str(SAMPLE).unwrap();
        let id = find_path_id(&raw, "private::Hidden").expect("sample names private::Hidden");
        raw["paths"]
            .as_object_mut()
            .unwrap()
            .remove(&id.to_string());
        if also_index {
            raw["index"]
                .as_object_mut()
                .unwrap()
                .remove(&id.to_string());
        }
        if let Some(p) = written {
            rename_path(&mut raw, id, p);
        }
        adapt(&raw.to_string()).expect("sample still adapts")
    }

    #[test]
    fn local_type_missing_from_paths_is_internal_without_target() {
        for (also_index, written) in [(false, None), (true, Some("crate::private::Hidden"))] {
            let s = hidden_without_paths(also_index, written);
            let ret = get(&s, "sample_api::leaks")
                .signature
                .as_ref()
                .unwrap()
                .returns
                .clone()
                .unwrap();
            assert_eq!((ret.origin, ret.target), (Origin::Internal, None));
        }
    }

    #[test]
    fn unknown_type_missing_everywhere_stays_unknown() {
        let s = hidden_without_paths(true, None);
        let ret = get(&s, "sample_api::leaks")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!((ret.origin, ret.target), (Origin::Unknown, None));
    }

    const LEAK: &str = include_str!("../../../languages/rust/fixtures/samples/leakdemo.json");

    fn leak_return(s: &Snapshot, id: &str) -> TypeRef {
        get(s, id)
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap()
    }

    #[test]
    fn leak_demo_pub_crate_type_is_kept_and_reached_by_peek() {
        let s = adapt(LEAK).unwrap();
        let internals = get(&s, "demo_lib::Internals");
        assert_eq!(internals.kind, Kind::Struct);
        assert_eq!(internals.visibility, Visibility::Internal);
        let r = leak_return(&s, "demo_lib::Client::peek");
        assert_eq!(
            (r.origin, r.target.as_deref()),
            (Origin::Internal, Some("demo_lib::Internals"))
        );
    }

    #[test]
    fn leak_demo_dependency_type_is_external() {
        let s = adapt(LEAK).unwrap();
        let r = leak_return(&s, "demo_lib::Client::headers");
        assert_eq!(r.text, "dep::Headers");
        assert_eq!(r.origin, Origin::External);
        assert_eq!(
            get(&s, "demo_lib::Client::fetch").visibility,
            Visibility::Public
        );
    }

    #[test]
    fn leak_demo_transport_trait_is_exposed_through_new() {
        let s = adapt(LEAK).unwrap();
        let t = get(&s, "demo_lib::Transport");
        assert_eq!((t.kind, t.visibility), (Kind::Trait, Visibility::Public));
        let new = get(&s, "demo_lib::Client::new");
        assert!(
            all_refs(new)
                .iter()
                .any(|r| r.target.as_deref() == Some("demo_lib::Transport"))
        );
    }

    #[test]
    fn rejects_bad_input() {
        let e = adapt("not json").unwrap_err().to_string();
        assert!(e.contains("not valid JSON"), "{e}");
        let e = adapt("[]").unwrap_err().to_string();
        assert!(e.contains("object"), "{e}");
        let e = adapt(r#"{"format_version": 60}"#).unwrap_err().to_string();
        assert!(e.contains("60") && e.contains("61"), "{e}");
        let e = adapt(r#"{"root": 0}"#).unwrap_err().to_string();
        assert!(e.contains("format_version"), "{e}");
        let e = adapt(r#"{"format_version": 61, "root": 0, "index": {}, "paths": {}}"#)
            .unwrap_err()
            .to_string();
        assert!(e.contains("root"), "{e}");
    }

    /// One rustdoc page: the skeleton `cargo doc` writes around `body`.
    fn rd_page(kind: &str, title: &str, body: &str) -> String {
        format!(
            r##"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc"><meta name="rustdoc-vars" data-rustdoc-version="1.96.0 (ac68faa20 2026-05-25)"><title>{title}</title></head><body class="rustdoc {kind}"><nav class="sidebar"><div class="sidebar-crate"><h2><a href="#">demo</a><span class="version">0.2.0</span></h2></div></nav><main><section id="main-content" class="content">{body}</section></main></body></html>"##
        )
    }

    const HTML_ROOT: &str = r##"<dl class="item-table reexports"><dt><code>pub use inner::<a class="struct" href="inner/struct.Pt.html" title="struct demo::inner::Pt">Pt</a> as Renamed;</code></dt></dl><dl class="item-table reexports"><dt><code>pub use <a class="trait" href="https://doc.rust-lang.org/1.96.0/core/clone/trait.Clone.html" title="trait core::clone::Clone">Clone</a>;</code></dt></dl>"##;

    const HTML_PT: &str = r##"<pre class="rust item-decl"><code>pub struct Pt&lt;T&gt; <div class="where">where T: Copy + 'static,</div>{
    pub x: T,
    <span class="comment">/* private fields */</span>
}</code></pre>
<h2 id="fields">Fields</h2>
<span id="structfield.x" class="structfield section-header"><a href="#structfield.x" class="anchor field">§</a><code>x: T</code></span>
<div class="docblock"><p>The x.</p></div>
<h2 id="implementations">Implementations</h2>
<div id="implementations-list"><details class="toggle implementors-toggle" open><summary><section id="impl-Pt%3CT%3E" class="impl"><h3 class="code-header">impl&lt;T&gt; <a class="struct" href="struct.Pt.html" title="struct demo::inner::Pt">Pt</a>&lt;T&gt;</h3></section></summary><div class="impl-items"><details class="toggle method-toggle" open><summary><section id="method.get" class="method"><h4 class="code-header">pub fn <a href="#method.get" class="fn">get</a>(&amp;self, n: <a class="primitive" href="https://doc.rust-lang.org/1.96.0/std/primitive.usize.html">usize</a>) -&gt; T</h4></section></summary><div class="docblock"><p>Gets.</p></div></details></div></details></div>
<h2 id="trait-implementations">Trait Implementations</h2>
<div id="trait-implementations-list"><details class="toggle implementors-toggle" open><summary><section id="impl-Clone-for-Pt%3CT%3E" class="impl"><h3 class="code-header">impl&lt;T: Clone&gt; <a class="trait" href="https://doc.rust-lang.org/1.96.0/core/clone/trait.Clone.html" title="trait core::clone::Clone">Clone</a> for <a class="struct" href="struct.Pt.html" title="struct demo::inner::Pt">Pt</a>&lt;T&gt;</h3></section></summary></details></div>"##;

    #[test]
    fn html_struct_fields_methods_and_impls() {
        let root = rd_page("mod crate", "demo - Rust", HTML_ROOT);
        let module = rd_page("mod", "demo::inner - Rust", "");
        let pt = rd_page("struct", "Pt in demo::inner - Rust", HTML_PT);
        let s = adapt_html(&[&root, &module, &pt]).unwrap();
        assert_eq!(s.package, "demo");
        assert_eq!(s.source.tool, "rustdoc-html");
        assert_eq!(s.source.tool_version.as_deref(), Some("1.96.0"));
        assert_eq!(get(&s, "demo").ext["crate_version"], "0.2.0");
        assert_eq!(get(&s, "demo::inner").kind, Kind::Package);
        let st = get(&s, "demo::inner::Pt");
        assert_eq!(
            (st.kind, st.parent.as_deref()),
            (Kind::Struct, Some("demo::inner"))
        );
        assert_eq!(st.ext["struct_kind"], "plain");
        assert_eq!(st.ext["has_stripped_fields"], true);
        assert_eq!(st.type_params[0].bounds[0].text, "Copy");
        assert_eq!(st.type_params[0].bounds[1].text, "'static");
        assert_eq!(st.supertypes[0].relation, "implements");
        assert_eq!(st.supertypes[0].ty.text, "Clone");
        assert_eq!(st.supertypes[0].ty.origin, Origin::Builtin);
        assert_eq!(st.ext["reexported_as"], json!(["demo::Renamed"]));
        let f = get(&s, "demo::inner::Pt.x");
        assert_eq!(
            (f.kind, f.ty.as_ref().unwrap().origin),
            (Kind::Field, Origin::TypeParam)
        );
        let m = get(&s, "demo::inner::Pt::get");
        assert_eq!(m.kind, Kind::Method);
        assert_eq!(m.docs.as_deref(), Some("Gets."));
        assert_eq!(m.ext["self_receiver"]["kind"], "ref");
        let sig = m.signature.as_ref().unwrap();
        assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "usize");
        assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
        assert_eq!(sig.returns.as_ref().unwrap().text, "T");
        assert_eq!(m.ext["impl_for"], "Pt<T>");
    }

    #[test]
    fn html_reexports_of_external_items_are_other_symbols() {
        let root = rd_page("mod crate", "demo - Rust", HTML_ROOT);
        let pt = rd_page("struct", "Pt in demo::inner - Rust", HTML_PT);
        let s = adapt_html(&[&root, &pt]).unwrap();
        let c = get(&s, "demo::Clone");
        assert_eq!(c.kind, Kind::Other);
        assert_eq!(c.ext["reexport_of"], "core::clone::Clone");
    }

    #[test]
    fn html_trait_items_supertraits_and_dyn_compatibility() {
        let tr = rd_page(
            "trait",
            "Tr in demo - Rust",
            r##"<pre class="rust item-decl"><code>pub trait Tr&lt;X&gt;: Clone + Send <div class="where">where X: Sized,</div>{
    type Out: Default;
    fn req(&amp;self, a: X) -&gt; Self::Out;
    fn prov(&amp;mut self) where Self: Sized { ... }
}</code></pre>
<div class="methods"><section id="associatedtype.Out" class="method"><h4 class="code-header">type Out: Default</h4></section></div>
<div class="methods"><section id="tymethod.req" class="method"><h4 class="code-header">fn req(&amp;self, a: X) -&gt; Self::Out</h4></section></div>
<div class="methods"><section id="method.prov" class="method"><h4 class="code-header">fn prov(&amp;mut self)<div class="where">where Self: Sized,</div></h4></section></div>
<h2 id="dyn-compatibility">Dyn Compatibility</h2><div class="dyn-compatibility-info"><p>This trait is <b>not</b> dyn compatible.</p></div>"##,
        );
        let root = rd_page("mod crate", "demo - Rust", "");
        let s = adapt_html(&[&root, &tr]).unwrap();
        let t = get(&s, "demo::Tr");
        assert_eq!(t.kind, Kind::Trait);
        assert_eq!(t.type_params[0].name, "X");
        assert_eq!(t.type_params[0].bounds[0].text, "Sized");
        let rels: Vec<_> = t
            .supertypes
            .iter()
            .map(|x| (x.relation.as_str(), x.ty.text.as_str()))
            .collect();
        assert_eq!(rels, [("extends", "Clone"), ("extends", "Send")]);
        assert_eq!(t.ext["dyn_compatible"], false);
        let req = get(&s, "demo::Tr::req");
        assert_eq!(req.kind, Kind::Method);
        assert!(req.modifiers.is_empty());
        assert_eq!(
            req.signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .text,
            "Self::Out"
        );
        assert!(
            get(&s, "demo::Tr::prov")
                .modifiers
                .contains(&"default".to_string())
        );
        assert_eq!(get(&s, "demo::Tr::Out").kind, Kind::TypeAlias);
    }

    #[test]
    fn html_enum_variants_and_their_fields() {
        let e = rd_page(
            "enum",
            "E in demo - Rust",
            r##"<pre class="rust item-decl"><code>pub enum E {
    A,
    B(u32, &amp;'static str),
    C {
        k: i64,
    },
    D,
}</code></pre>
<h2 id="variants">Variants</h2><div class="variants">
<section id="variant.A" class="variant"><h3 class="code-header">A</h3></section>
<section id="variant.B" class="variant"><h3 class="code-header">B(u32, &amp;'static str)</h3></section>
<section id="variant.C" class="variant"><h3 class="code-header">C</h3></section>
<div class="sub-variant" id="variant.C.fields"><h4>Fields</h4><div class="sub-variant-field">§<code>k: i64</code></div></div>
<section id="variant.D" class="variant"><h3 class="code-header">D = 5</h3></section></div>"##,
        );
        let root = rd_page("mod crate", "demo - Rust", "");
        let s = adapt_html(&[&root, &e]).unwrap();
        assert_eq!(get(&s, "demo::E::A").kind, Kind::EnumCase);
        assert_eq!(get(&s, "demo::E::D").value.as_deref(), Some("5"));
        assert_eq!(
            get(&s, "demo::E::B.1").ty.as_ref().unwrap().text,
            "&'static str"
        );
        assert_eq!(
            get(&s, "demo::E::B.0").ty.as_ref().unwrap().origin,
            Origin::Builtin
        );
        assert_eq!(get(&s, "demo::E::C.k").ty.as_ref().unwrap().text, "i64");
    }

    #[test]
    fn html_hidden_tuple_variant_field_is_stripped_not_retyped() {
        let root = rd_page("mod crate", "demo - Rust", "");
        let e = rd_page(
            "enum",
            "E in demo - Rust",
            r##"<pre class="rust item-decl"><code>pub enum E {
    B(u8, /* private fields */),
}</code></pre>
<h2 id="variants">Variants</h2><div class="variants">
<section id="variant.B" class="variant"><h3 class="code-header">B(u8, _)</h3></section></div>"##,
        );
        let s = adapt_html(&[&root, &e]).unwrap();
        assert_eq!(get(&s, "demo::E::B.0").ty.as_ref().unwrap().text, "u8");
        assert!(s.symbols.iter().all(|x| x.id != "demo::E::B.1"));
        assert_eq!(get(&s, "demo::E::B").ext["stripped_positions"], json!([1]));
    }

    #[test]
    fn html_free_function_signature_and_bounds() {
        let f = rd_page(
            "fn",
            "make in demo - Rust",
            r##"<pre class="rust item-decl"><code>pub const unsafe fn make&lt;T, U&gt;(x: T, f: impl Fn(&amp;T) -&gt; U, ...) -&gt; Option&lt;U&gt;<div class="where">where T: Clone,
    U: Default,</div></code></pre>"##,
        );
        let root = rd_page("mod crate", "demo - Rust", "");
        let s = adapt_html(&[&root, &f]).unwrap();
        let m = get(&s, "demo::make");
        assert_eq!(m.kind, Kind::Function);
        assert_eq!(m.modifiers, ["const", "unsafe"]);
        let sig = m.signature.as_ref().unwrap();
        assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "impl Fn(&T) -> U");
        assert_eq!(sig.returns.as_ref().unwrap().text, "Option<U>");
        assert_eq!(m.type_params[0].bounds[0].text, "Clone");
        assert_eq!(m.type_params[1].bounds[0].text, "Default");
    }

    #[test]
    fn html_rejects_input_that_is_not_rustdoc() {
        let e = adapt_html(&[]).unwrap_err().to_string();
        assert!(e.contains("no rustdoc HTML pages"), "{e}");
        let e = adapt_html(&["<html><body>plain</body></html>"])
            .unwrap_err()
            .to_string();
        assert!(e.contains("no rustdoc HTML pages"), "{e}");
        let module = rd_page("mod", "demo::inner - Rust", "");
        let e = adapt_html(&[&module]).unwrap_err().to_string();
        assert!(e.contains("crate root"), "{e}");
    }

    #[test]
    fn html_skips_the_all_items_page() {
        let root = rd_page("mod crate", "demo - Rust", "");
        let all = rd_page(
            "mod",
            "List of all items in this crate - Rust",
            "<h1>All</h1>",
        );
        let s = adapt_html(&[&root, &all]).unwrap();
        assert_eq!(s.symbols.len(), 1);
        assert_eq!(s.symbols[0].id, "demo");
    }
}
