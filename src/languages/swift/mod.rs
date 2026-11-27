//! Swift adapter: converts SwiftPM / `swift-symbolgraph-extract` symbol graphs
//! (`formatVersion` 0.x) into the shared [`Snapshot`].
//!
//! `adapt` takes one `<Module>.symbols.json`; `adapt_many` merges a module graph with its
//! `<Module>@<ExtMod>.symbols.json` extension graphs (symbols are deduplicated by USR).
//!
//! Decisions:
//! - Ids are `Module.Path.To.symbol` built from `pathComponents` (callables already carry their
//!   argument labels, e.g. `init(registry:username:password:)`). A member whose `memberOf`
//!   target is in the input takes `<parent id>.<last component>`; otherwise the module prefix
//!   is the `swiftExtension.extendedModule` (members of external types) or the graph's module.
//!   Colliding ids (overloads differing only by type) get `~<param types>`, then `~<n>`.
//!   USRs are never ids; they live in `ext["usr"]`.
//! - `parent` comes from `memberOf`/`requirementOf`/`optionalRequirementOf` when the target is
//!   in the input; otherwise it is `None` and the would-be container id goes in `ext["container"]`.
//! - Symbols whose USR contains `::SYNTHESIZED::` are skipped (stdlib/superclass noise); one
//!   `Unresolved` entry reports how many were skipped. Relationships touching them are dropped.
//! - `open` -> `Visibility::Public` plus modifier `open`; `package` -> `Internal` plus modifier
//!   `package`; `fileprivate` -> `Private` plus modifier `fileprivate`.
//! - `Symbol::internal` is set for SPI symbols and names starting with `_`.
//! - Modifiers are the keyword fragments before the introducer (`static`, `final`, `override`,
//!   `mutating`, ...), plus `async`/`rethrows`/`open`/`let`; attributes (`@discardableResult`)
//!   go to `annotations`. Type members of `type.*` kinds always carry `static`.
//! - Signatures are parsed from the declaration text. `Param::name` is the internal name; the
//!   call-site labels are kept in `ext["param_labels"]` (`_` for none). `Param::default` is the
//!   default expression, `optional` means "has a default". Plain `throws` becomes a throws entry
//!   `any Error`; typed throws keeps its type. Failable inits set `ext["failable"]`.
//! - Types stay as written. `TypeRef::origin`/`target` are resolved from the `preciseIdentifier`
//!   of type tokens: USRs without a module length prefix are stdlib (`Builtin`), others are
//!   `Internal` when the module is one of the analysed modules (`own`: every input graph's
//!   `module.name`, so sibling modules of one package count), else `External`; `target` is set
//!   only when the referenced symbol is in the input. A generic parameter in scope (its own, or one of an
//!   enclosing type) is `TypeParam`; `Any`/`AnyObject` carry no precise id and are `Builtin`;
//!   a type of the package that the input leaves out is `Internal` without `target`.
//!   Supertype targets outside the input are `External`
//!   (or `Builtin` for `Swift.*`) using `targetFallback`; none of that is reported as unresolved.
//! - Deprecation comes from `availability[]` (`isUnconditionallyDeprecated` or a `deprecated`
//!   version; `obsoleted` means `for_removal`); the raw availability is kept in `ext`.
//! - `location` and the rest of every raw symbol, relationship, `metadata` and `module` are kept
//!   verbatim in `ext["swift_symbol"]`, `ext["swift_relationships"]` and (on the first symbol,
//!   since the model has no snapshot-level `ext`) `ext["swift_graphs"]`; skipped synthesized
//!   symbols and relationships without a live source go there too.

use crate::model::*;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize, Default, Clone)]
struct Frag {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    spelling: String,
    #[serde(default, rename = "preciseIdentifier")]
    precise: Option<String>,
}

#[derive(Deserialize)]
struct Graph {
    metadata: Option<Meta>,
    module: ModuleInfo,
    symbols: Vec<Sym>,
    #[serde(default)]
    relationships: Vec<Rel>,
    /// `metadata` and `module` as written, for `ext["swift_graphs"]`.
    #[serde(skip)]
    raw_head: Value,
}

#[derive(Deserialize)]
struct Meta {
    #[serde(default, rename = "formatVersion")]
    format_version: Option<Ver>,
    #[serde(default)]
    generator: Option<String>,
}

#[derive(Deserialize)]
struct Ver {
    #[serde(default)]
    major: u64,
    #[serde(default)]
    minor: u64,
    #[serde(default)]
    patch: u64,
}

#[derive(Deserialize)]
struct ModuleInfo {
    name: String,
}

#[derive(Deserialize, Clone)]
struct Sym {
    kind: KindInfo,
    identifier: Ident,
    #[serde(default, rename = "pathComponents")]
    path: Vec<String>,
    #[serde(default, rename = "declarationFragments")]
    decl: Vec<Frag>,
    #[serde(default, rename = "accessLevel")]
    access: String,
    #[serde(default, rename = "docComment")]
    doc: Option<Doc>,
    #[serde(default, rename = "functionSignature")]
    sig: Option<FnSig>,
    #[serde(default, rename = "swiftGenerics")]
    generics: Option<Generics>,
    #[serde(default)]
    availability: Vec<Value>,
    #[serde(default, rename = "swiftExtension")]
    ext_info: Option<ExtInfo>,
    #[serde(default)]
    spi: Option<bool>,
    /// Generic parameters of the enclosing types (not this symbol's own), filled in after
    /// the graphs are read from the `memberOf` relationships.
    #[serde(skip)]
    outer_tparams: Vec<String>,
    /// The symbol exactly as the tool wrote it (kept in `ext["swift_symbol"]`).
    #[serde(skip)]
    raw: Value,
}

#[derive(Deserialize, Clone)]
struct KindInfo {
    identifier: String,
}
#[derive(Deserialize, Clone)]
struct Ident {
    precise: String,
}
#[derive(Deserialize, Clone)]
struct Doc {
    #[serde(default)]
    lines: Vec<DocLine>,
}
#[derive(Deserialize, Clone)]
struct DocLine {
    #[serde(default)]
    text: String,
}
#[derive(Deserialize, Clone, Default)]
struct FnSig {
    #[serde(default)]
    parameters: Vec<FnParam>,
    #[serde(default)]
    returns: Vec<Frag>,
}
#[derive(Deserialize, Clone, Default)]
struct FnParam {
    #[serde(default, rename = "declarationFragments")]
    decl: Vec<Frag>,
}
#[derive(Deserialize, Clone, Default)]
struct Generics {
    #[serde(default)]
    parameters: Vec<GParam>,
    #[serde(default)]
    constraints: Vec<GConstraint>,
}
#[derive(Deserialize, Clone)]
struct GParam {
    name: String,
}
#[derive(Deserialize, Clone)]
struct GConstraint {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    lhs: String,
    #[serde(default)]
    rhs: String,
}
#[derive(Deserialize, Clone)]
struct ExtInfo {
    #[serde(default, rename = "extendedModule")]
    module: Option<String>,
    #[serde(default, rename = "typeKind")]
    type_kind: Option<String>,
}

#[derive(Deserialize)]
struct Rel {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    target: String,
    #[serde(default, rename = "targetFallback")]
    fallback: Option<String>,
    #[serde(default, rename = "swiftConstraints")]
    constraints: Option<Value>,
    /// The relationship as written (kept in `ext["swift_relationships"]`).
    #[serde(skip)]
    raw: Value,
}

/// Convert one symbol-graph file into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    adapt_many(&[input])
}

/// Merge several symbol-graph files (module graph plus extension graphs) into one snapshot.
pub fn adapt_many(inputs: &[&str]) -> Result<Snapshot> {
    if inputs.is_empty() {
        bail!("no swift symbol graph input given");
    }
    let mut graphs = Vec::new();
    for (i, text) in inputs.iter().enumerate() {
        let raw: Value = serde_json::from_str(text)
            .with_context(|| format!("invalid swift symbol graph (input {i})"))?;
        let mut g: Graph = serde_json::from_value(raw.clone())
            .with_context(|| format!("invalid swift symbol graph (input {i})"))?;
        for (n, sym) in g.symbols.iter_mut().enumerate() {
            sym.raw = raw["symbols"][n].clone();
        }
        for (n, rel) in g.relationships.iter_mut().enumerate() {
            rel.raw = raw["relationships"][n].clone();
        }
        g.raw_head = json!({"metadata": raw["metadata"], "module": raw["module"]});
        if let Some(v) = g.metadata.as_ref().and_then(|m| m.format_version.as_ref())
            && v.major != 0
        {
            bail!("unsupported symbol graph format major version {}", v.major);
        }
        graphs.push(g);
    }
    let package = graphs[0].module.name.clone();
    let own: BTreeSet<String> = graphs.iter().map(|g| g.module.name.clone()).collect();
    let (mut fv, mut gen_) = (None, None);
    for g in &graphs {
        if let Some(m) = &g.metadata {
            if fv.is_none() {
                fv = m
                    .format_version
                    .as_ref()
                    .map(|v| format!("{}.{}.{}", v.major, v.minor, v.patch));
            }
            if gen_.is_none() {
                gen_ = m.generator.clone();
            }
        }
    }

    // Collect live symbols by USR; extension graphs may repeat symbols.
    let mut by_usr: BTreeMap<String, (Sym, String)> = BTreeMap::new();
    let mut synthesized = 0usize;
    let mut synth_usrs = BTreeSet::new();
    for g in &graphs {
        for s in &g.symbols {
            let usr = &s.identifier.precise;
            if usr.contains("::SYNTHESIZED::") {
                if synth_usrs.insert(usr.clone()) {
                    synthesized += 1;
                }
                continue;
            }
            by_usr
                .entry(usr.clone())
                .or_insert_with(|| (s.clone(), g.module.name.clone()));
        }
    }
    // Generic parameters of every enclosing type, so a member's `T` is recognised as a parameter.
    let member_of: BTreeMap<String, String> = graphs
        .iter()
        .flat_map(|g| g.relationships.iter())
        .filter(|r| r.kind == "memberOf")
        .map(|r| (r.source.clone(), r.target.clone()))
        .collect();
    let outer: Vec<(String, Vec<String>)> = by_usr
        .keys()
        .map(|usr| {
            let mut names = vec![];
            let mut cur = member_of.get(usr).cloned();
            for _ in 0..64 {
                let Some(u) = cur else { break };
                if let Some((s, _)) = by_usr.get(&u) {
                    names.extend(
                        s.generics
                            .iter()
                            .flat_map(|g| g.parameters.iter().map(|p| p.name.clone())),
                    );
                }
                cur = member_of.get(&u).cloned();
            }
            (usr.clone(), names)
        })
        .collect();
    for (usr, names) in outer {
        if let Some((s, _)) = by_usr.get_mut(&usr) {
            s.outer_tparams = names;
        }
    }

    let mut unresolved = Vec::new();
    if synthesized > 0 {
        unresolved.push(Unresolved {
            symbol: None,
            reason: format!("skipped {synthesized} synthesized symbols (::SYNTHESIZED:: USRs)"),
        });
    }

    // Parent links.
    let mut parent_usr: BTreeMap<String, String> = BTreeMap::new();
    let mut req_kind: BTreeMap<String, &'static str> = BTreeMap::new();
    let mut seen_rel = BTreeSet::new();
    for g in &graphs {
        for r in &g.relationships {
            if synth_usrs.contains(&r.source) || synth_usrs.contains(&r.target) {
                continue;
            }
            let key = (r.kind.clone(), r.source.clone(), r.target.clone());
            if !seen_rel.insert(key) {
                continue;
            }
            match r.kind.as_str() {
                "memberOf" | "requirementOf" | "optionalRequirementOf" => {
                    if by_usr.contains_key(&r.source) && by_usr.contains_key(&r.target) {
                        parent_usr.insert(r.source.clone(), r.target.clone());
                    }
                    if r.kind == "requirementOf" {
                        req_kind.insert(r.source.clone(), "required");
                    } else if r.kind == "optionalRequirementOf" {
                        req_kind.insert(r.source.clone(), "optional");
                    }
                }
                _ => {}
            }
        }
    }

    // Assign ids shallow-first so children can build on parent ids.
    let mut order: Vec<&String> = by_usr.keys().collect();
    order.sort_by_key(|u| (by_usr[*u].0.path.len(), (*u).clone()));
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    let mut level_start = 0;
    while level_start < order.len() {
        let depth = by_usr[order[level_start]].0.path.len();
        let mut level_end = level_start;
        while level_end < order.len() && by_usr[order[level_end]].0.path.len() == depth {
            level_end += 1;
        }
        let mut groups: BTreeMap<String, Vec<&String>> = BTreeMap::new();
        for usr in &order[level_start..level_end] {
            let (s, module) = &by_usr[*usr];
            groups
                .entry(base_id(s, module, usr, &parent_usr, &ids))
                .or_default()
                .push(usr);
        }
        for (base, usrs) in groups {
            if usrs.len() == 1 {
                ids.insert(usrs[0].clone(), base);
                continue;
            }
            let mut used = BTreeSet::new();
            let mut keyed: Vec<(String, &String)> = usrs
                .iter()
                .map(|u| (disambiguator(&by_usr[*u].0), *u))
                .collect();
            keyed.sort();
            for (n, (dis, usr)) in keyed.into_iter().enumerate() {
                let mut id = format!("{base}~{dis}");
                if dis.is_empty() || !used.insert(id.clone()) {
                    id = format!("{base}~{n}");
                    used.insert(id.clone());
                }
                ids.insert(usr.clone(), id);
            }
        }
        level_start = level_end;
    }

    let mut symbols: BTreeMap<String, Symbol> = BTreeMap::new();
    let mut usr_of_id: BTreeMap<String, String> = BTreeMap::new();
    for (usr, (s, module)) in &by_usr {
        let id = ids[usr].clone();
        let mut sym = build_symbol(s, &id, &own, &ids, &mut unresolved);
        sym.parent = parent_usr.get(usr).and_then(|p| ids.get(p)).cloned();
        if sym.parent.is_none() && s.path.len() > 1 {
            let container = id
                .rsplit_once('.')
                .map(|x| x.0.to_string())
                .unwrap_or_default();
            let _ = module;
            sym.ext.insert("container".into(), json!(container));
        }
        if let Some(k) = req_kind.get(usr) {
            sym.ext.insert("protocol_requirement".into(), json!(k));
            if *k == "optional" {
                sym.modifiers.push("optional".into());
            }
        }
        usr_of_id.insert(id.clone(), usr.clone());
        symbols.insert(id, sym);
    }

    // Remaining relationships.
    let mut seen_rel = BTreeSet::new();
    for g in &graphs {
        for r in &g.relationships {
            if synth_usrs.contains(&r.source) || synth_usrs.contains(&r.target) {
                continue;
            }
            if !seen_rel.insert((r.kind.clone(), r.source.clone(), r.target.clone())) {
                continue;
            }
            let src_id = ids.get(&r.source);
            match r.kind.as_str() {
                "memberOf" | "requirementOf" | "optionalRequirementOf" => {
                    if src_id.is_none() {
                        unresolved.push(Unresolved {
                            symbol: None,
                            reason: format!(
                                "{} relationship with unknown source {}",
                                r.kind, r.source
                            ),
                        });
                    }
                }
                "conformsTo" | "inheritsFrom" => {
                    let Some(sid) = src_id else {
                        unresolved.push(Unresolved {
                            symbol: None,
                            reason: format!(
                                "{} relationship with unknown source {}",
                                r.kind, r.source
                            ),
                        });
                        continue;
                    };
                    let mut ty = match ids.get(&r.target) {
                        Some(tid) => {
                            let t = &by_usr[&r.target].0;
                            let mut tr = TypeRef::text(t.path.join("."));
                            tr.origin = Origin::Internal;
                            tr.target = Some(tid.clone());
                            tr
                        }
                        None => {
                            let text = r
                                .fallback
                                .clone()
                                .or_else(|| demangle(&r.target))
                                .unwrap_or_else(|| r.target.clone());
                            let mut tr = TypeRef::text(text.clone());
                            tr.origin = if text.starts_with("Swift.") {
                                Origin::Builtin
                            } else {
                                classify(&r.target, &own)
                            };
                            if tr.origin == Origin::Builtin || tr.origin == Origin::Unknown {
                                tr.origin = if text.starts_with("Swift.") {
                                    Origin::Builtin
                                } else {
                                    Origin::External
                                };
                            }
                            tr
                        }
                    };
                    ty.nullable = None;
                    let relation = if r.kind == "conformsTo" {
                        "conforms"
                    } else {
                        "extends"
                    };
                    let sym = symbols.get_mut(sid).expect("source id exists");
                    if let Some(c) = &r.constraints {
                        let list = sym
                            .ext
                            .entry("conditional_conformances".into())
                            .or_insert(json!({}));
                        list[ty.text.clone()] = c.clone();
                    }
                    sym.supertypes.push(Supertype {
                        relation: relation.into(),
                        ty,
                    });
                }
                "overrides" | "defaultImplementationOf" => {
                    let Some(sid) = src_id else { continue };
                    let name = match ids.get(&r.target) {
                        Some(t) => t.clone(),
                        None => r.fallback.clone().unwrap_or_else(|| r.target.clone()),
                    };
                    let key = if r.kind == "overrides" {
                        "overrides"
                    } else {
                        "default_implementation_of"
                    };
                    symbols
                        .get_mut(sid)
                        .expect("source id exists")
                        .ext
                        .insert(key.into(), json!(name));
                }
                "extensionTo" => {
                    let Some(sid) = src_id else { continue };
                    let name = r.fallback.clone().unwrap_or_else(|| r.target.clone());
                    symbols
                        .get_mut(sid)
                        .expect("source id exists")
                        .ext
                        .insert("extends".into(), json!(name));
                }
                other => {
                    unresolved.push(Unresolved {
                        symbol: src_id.cloned(),
                        reason: format!("unmapped relationship kind {other}"),
                    });
                }
            }
        }
    }
    keep_raw(&graphs, &ids, &synth_usrs, &mut symbols);
    for s in symbols.values_mut() {
        s.supertypes
            .sort_by(|a, b| (&a.relation, &a.ty.text).cmp(&(&b.relation, &b.ty.text)));
        s.supertypes
            .dedup_by(|a, b| a.relation == b.relation && a.ty.text == b.ty.text);
    }
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    unresolved.dedup_by(|a, b| a.symbol == b.symbol && a.reason == b.reason);

    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "swift".into(),
        package,
        source: SourceInfo {
            tool: "swift-symbolgraph-extract".into(),
            tool_version: gen_,
            format_version: fv,
        },
        symbols: symbols.into_values().collect(),
        unresolved,
    })
}

fn base_id(
    s: &Sym,
    module: &str,
    usr: &str,
    parents: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
) -> String {
    let last = s.path.last().cloned().unwrap_or_default();
    let suffix = if s.kind.identifier == "swift.extension" {
        "#extension"
    } else {
        ""
    };
    if let Some(pid) = parents.get(usr).and_then(|p| ids.get(p)) {
        return format!("{pid}.{last}{suffix}");
    }
    let prefix = s
        .ext_info
        .as_ref()
        .and_then(|e| e.module.clone())
        .unwrap_or_else(|| module.to_string());
    format!("{prefix}.{}{suffix}", s.path.join("."))
}

/// Types of the parameters plus staticness; used only to split colliding ids.
fn disambiguator(s: &Sym) -> String {
    let text = frag_text(&s.decl);
    let mut out = String::new();
    if let Some((params, tail)) = parse_callable(s, &text) {
        let tys: Vec<String> = params
            .iter()
            .map(|p| p.ty.as_ref().map(|t| t.text.clone()).unwrap_or_default())
            .collect();
        out = tys.join(",");
        if let Some(r) = tail.returns {
            out.push_str(&format!("->{}", r.text));
        }
    } else if let Some(t) = property_type(s, &text) {
        out = t;
    }
    if s.kind.identifier.contains("type.") {
        out = format!("static:{out}");
    }
    out
}

fn frag_text(f: &[Frag]) -> String {
    f.iter().map(|x| x.spelling.as_str()).collect()
}

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn introducers(kind: &str) -> &'static [&'static str] {
    match kind {
        "swift.struct" => &["struct"],
        "swift.class" => &["class", "actor"],
        "swift.enum" => &["enum"],
        "swift.protocol" => &["protocol"],
        "swift.typealias" => &["typealias"],
        "swift.enum.case" => &["case"],
        "swift.init" => &["init"],
        "swift.method" | "swift.type.method" | "swift.func" | "swift.func.op" => &["func"],
        "swift.property" | "swift.type.property" | "swift.var" | "swift.ivar" => &["var", "let"],
        "swift.subscript" | "swift.type.subscript" => &["subscript"],
        "swift.associatedtype" => &["associatedtype"],
        "swift.macro" => &["macro"],
        "swift.deinit" => &["deinit"],
        "swift.extension" => &["extension"],
        _ => &[],
    }
}

fn kind_of(id: &str, has_parent: bool) -> Kind {
    match id {
        "swift.struct" => Kind::Struct,
        "swift.class" => Kind::Class,
        "swift.enum" => Kind::Enum,
        "swift.protocol" => Kind::Protocol,
        "swift.typealias" | "swift.associatedtype" => Kind::TypeAlias,
        "swift.enum.case" => Kind::EnumCase,
        "swift.init" => Kind::Constructor,
        "swift.method"
        | "swift.type.method"
        | "swift.subscript"
        | "swift.type.subscript"
        | "swift.deinit" => Kind::Method,
        "swift.func" | "swift.func.op" => {
            if has_parent {
                Kind::Method
            } else {
                Kind::Function
            }
        }
        "swift.property" | "swift.type.property" => Kind::Property,
        "swift.var" => Kind::Variable,
        "swift.ivar" => Kind::Field,
        "swift.macro" => Kind::Macro,
        "swift.extension" => Kind::Extension,
        _ => Kind::Other,
    }
}

// ---- bracket-aware text helpers -------------------------------------------------------

fn delta(prev: Option<char>, c: char) -> i32 {
    match c {
        '(' | '[' | '{' | '<' => 1,
        ')' | ']' | '}' => -1,
        '>' if prev != Some('-') => -1,
        _ => 0,
    }
}

fn find_top(s: &str, pat: &str) -> Option<usize> {
    let mut depth = 0;
    let mut prev = None;
    for (i, c) in s.char_indices() {
        if depth == 0 && s[i..].starts_with(pat) {
            return Some(i);
        }
        depth += delta(prev, c);
        prev = Some(c);
    }
    None
}

fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let (mut depth, mut start, mut prev) = (0, 0, None);
    for (i, c) in s.char_indices() {
        if depth == 0 && c == sep {
            out.push(s[start..i].trim().to_string());
            start = i + c.len_utf8();
        }
        depth += delta(prev, c);
        prev = Some(c);
    }
    let last = s[start..].trim();
    if !last.is_empty() || !out.is_empty() {
        out.push(last.to_string());
    }
    out
}

struct Tail {
    is_async: bool,
    rethrows: bool,
    throws: Vec<TypeRef>,
    returns: Option<TypeRef>,
}

/// Index of the introducer keyword fragment.
fn intro_index(s: &Sym) -> Option<usize> {
    let set = introducers(&s.kind.identifier);
    s.decl
        .iter()
        .position(|f| f.kind == "keyword" && set.contains(&f.spelling.as_str()))
}

fn lookup(s: &Sym) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let sig = s.sig.as_ref();
    let all = s
        .decl
        .iter()
        .chain(sig.into_iter().flat_map(|f| f.returns.iter()))
        .chain(
            sig.into_iter()
                .flat_map(|f| f.parameters.iter().flat_map(|p| p.decl.iter())),
        );
    for f in all {
        if f.kind == "typeIdentifier"
            && let Some(p) = &f.precise
        {
            m.entry(f.spelling.clone()).or_insert_with(|| p.clone());
        }
    }
    let own = s
        .generics
        .iter()
        .flat_map(|g| g.parameters.iter().map(|p| &p.name));
    for n in own.chain(s.outer_tparams.iter()) {
        m.entry(n.clone()).or_insert_with(|| TYPE_PARAM.to_string());
    }
    m
}

/// Value in a [`lookup`] map that marks a generic parameter in scope rather than a USR.
const TYPE_PARAM: &str = "<type-param>";

/// Parsed parameters and tail for callable-like declarations (needs only the symbol).
fn parse_callable(s: &Sym, text: &str) -> Option<(Vec<Param>, Tail)> {
    let (params, tail, _) = parse_callable_full(s, text, &BTreeMap::new(), &BTreeSet::new())?;
    Some((params, tail))
}

fn parse_callable_full(
    s: &Sym,
    text: &str,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> Option<(Vec<Param>, Tail, Vec<String>)> {
    let kind = s.kind.identifier.as_str();
    if !matches!(
        kind,
        "swift.method"
            | "swift.type.method"
            | "swift.func"
            | "swift.func.op"
            | "swift.init"
            | "swift.subscript"
            | "swift.type.subscript"
            | "swift.enum.case"
            | "swift.macro"
    ) {
        return None;
    }
    let idx = intro_index(s)?;
    let intro_end: usize = s.decl[..=idx].iter().map(|f| f.spelling.len()).sum();
    // Text-kind mask per byte, so operator names are not mistaken for generic brackets.
    let mut mask = Vec::with_capacity(text.len());
    for f in &s.decl {
        mask.extend(std::iter::repeat_n(f.kind == "text", f.spelling.len()));
    }
    let mut d = 0;
    let mut open = None;
    let mut prev = None;
    for (i, c) in text[intro_end..].char_indices() {
        let at = intro_end + i;
        if mask.get(at).copied().unwrap_or(false) {
            match c {
                '<' => d += 1,
                '>' if prev != Some('-') => d -= 1,
                '(' if d == 0 => {
                    open = Some(at);
                    break;
                }
                _ => {}
            }
        }
        prev = Some(c);
    }
    let lookup = lookup(s);
    let Some(open) = open else {
        return Some((
            vec![],
            Tail {
                is_async: false,
                rethrows: false,
                throws: vec![],
                returns: None,
            },
            vec![],
        ));
    };
    let mut depth = 0;
    let mut prev = None;
    let mut close = None;
    for (i, c) in text[open..].char_indices() {
        depth += delta(prev, c);
        prev = Some(c);
        if depth == 0 {
            close = Some(open + i);
            break;
        }
    }
    let close = close?;
    let inner = &text[open + 1..close];
    let after = text[close + 1..].trim();
    let mut params = Vec::new();
    let mut labels = Vec::new();
    for (i, chunk) in split_top(inner, ',').into_iter().enumerate() {
        if chunk.is_empty() {
            continue;
        }
        let (names, rest) = match find_top(&chunk, ":") {
            Some(p) => (
                chunk[..p].trim().to_string(),
                chunk[p + 1..].trim().to_string(),
            ),
            None => (String::new(), chunk.trim().to_string()),
        };
        let toks: Vec<&str> = names.split_whitespace().collect();
        let (label, name) = match toks.as_slice() {
            [] => ("_".to_string(), format!("_{i}")),
            [one] => (one.to_string(), one.to_string()),
            [a, b, ..] => (a.to_string(), b.to_string()),
        };
        let (mut ty_text, default) = match find_top(&rest, " = ") {
            Some(p) => (
                rest[..p].trim().to_string(),
                Some(rest[p + 3..].trim().to_string()),
            ),
            None => (rest.clone(), None),
        };
        let mut pk = if label == "_" {
            ParamKind::PositionalOnly
        } else {
            ParamKind::KeywordOnly
        };
        let mut is_inout = false;
        if let Some(r) = ty_text.strip_prefix("inout ") {
            ty_text = r.trim().to_string();
            is_inout = true;
        }
        let mut variadic = false;
        if let Some(r) = ty_text.strip_suffix("...") {
            ty_text = r.trim().to_string();
            variadic = true;
        }
        if variadic {
            pk = ParamKind::Variadic;
        } else if is_inout {
            pk = ParamKind::ByRef;
        } else if is_closure(&ty_text) {
            pk = ParamKind::Block;
        }
        let ty = if ty_text.is_empty() {
            None
        } else {
            Some(make_type(&ty_text, &lookup, ids, own))
        };
        params.push(Param {
            name,
            kind: pk,
            ty,
            optional: default.is_some(),
            default,
        });
        labels.push(label);
    }
    // Tail: [async] [throws|rethrows[(T)]] [-> R] [where ...]
    let (pre, ret_part) = match find_top(after, "->") {
        Some(p) => (&after[..p], Some(after[p + 2..].trim())),
        None => (after, None),
    };
    let pre_nowhere = match find_top(pre, "where ") {
        Some(p) => &pre[..p],
        None => pre,
    };
    let mut tail = Tail {
        is_async: false,
        rethrows: false,
        throws: vec![],
        returns: None,
    };
    tail.is_async = pre_nowhere
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "async");
    let rest = pre_nowhere;
    for kw in ["rethrows", "throws"] {
        if let Some(p) = rest.find(kw) {
            if kw == "rethrows" {
                tail.rethrows = true;
            }
            let after_kw = rest[p + kw.len()..].trim_start();
            if let Some(inner) = after_kw.strip_prefix('(')
                && let Some(e) = inner.find(')')
            {
                tail.throws
                    .push(make_type(inner[..e].trim(), &lookup, ids, own));
            } else {
                tail.throws.push(TypeRef::text("any Error"));
            }
            break;
        }
    }
    if let Some(r) = ret_part {
        let r = match find_top(r, " where ") {
            Some(p) => &r[..p],
            None => r,
        };
        let r = norm(r);
        if !r.is_empty() {
            tail.returns = Some(make_type(&r, &lookup, ids, own));
        }
    }
    Some((params, tail, labels))
}

fn is_closure(t: &str) -> bool {
    let mut t = t.trim();
    while let Some(r) = t.strip_prefix('@') {
        t = r.split_once(' ').map(|x| x.1).unwrap_or("").trim();
    }
    let t = t.trim_end_matches(['?', '!']);
    find_top(t, "->").is_some()
        || find_top(t.trim_start_matches('(').trim_end_matches(')'), "->").is_some()
}

fn property_type(s: &Sym, text: &str) -> Option<String> {
    let idx = intro_index(s)?;
    let intro_end: usize = s.decl[..=idx].iter().map(|f| f.spelling.len()).sum();
    let rest = &text[intro_end..];
    let p = find_top(rest, ":")?;
    let mut ty = rest[p + 1..].trim();
    if let Some(w) = find_top(ty, " where ") {
        ty = ty[..w].trim();
    }
    if let Some(b) = find_top(ty, " {") {
        ty = ty[..b].trim();
    }
    if let Some(b) = find_top(ty, " = ") {
        ty = ty[..b].trim();
    }
    Some(norm(ty))
}

// ---- types -------------------------------------------------------------------------------

/// Origin of a referenced USR. `own` is the package: every module analysed in this run, that
/// is each graph's `module.name` (the module graph plus its extension graphs). A type from a
/// module in `own` is `Internal` even when its declaration is not in the input (the caller
/// leaves `target` empty then). Any other named module is `External`, and the Swift standard
/// library (`Swift`, or USRs with no module prefix) is `Builtin`.
fn classify(usr: &str, own: &BTreeSet<String>) -> Origin {
    let Some(rest) = usr.strip_prefix("s:").or_else(|| usr.strip_prefix("c:")) else {
        return Origin::Unknown;
    };
    if usr.starts_with("c:") {
        return Origin::External;
    }
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Origin::Builtin;
    }
    let n: usize = digits.parse().unwrap_or(0);
    let module = rest[digits.len()..].chars().take(n).collect::<String>();
    if module == "Swift" {
        Origin::Builtin
    } else if own.contains(&module) {
        Origin::Internal
    } else {
        Origin::External
    }
}

/// Best-effort name from a simple USR such as `s:18TestcontainersCore18WaitStrategyTargetP`:
/// length-prefixed identifiers joined by dots.
fn demangle(usr: &str) -> Option<String> {
    let mut rest = usr.strip_prefix("s:")?;
    let mut parts = Vec::new();
    loop {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            break;
        }
        let n: usize = digits.parse().ok()?;
        let body = rest.get(digits.len()..digits.len() + n)?;
        parts.push(body.to_string());
        rest = &rest[digits.len() + n..];
    }
    if parts.len() < 2 {
        None
    } else {
        Some(parts.join("."))
    }
}

fn make_type(
    text: &str,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> TypeRef {
    let text = norm(text);
    let mut core = text.as_str();
    let mut nullable = false;
    if let Some(c) = core.strip_suffix('?').or_else(|| core.strip_suffix('!')) {
        core = c.trim();
        nullable = true;
    }
    let mut tr = TypeRef::text(text.clone());
    let mut args = Vec::new();
    let mut base = core.to_string();
    if let Some(inner) = core.strip_prefix('[').and_then(|c| c.strip_suffix(']')) {
        base.clear();
        tr.origin = Origin::Builtin;
        match find_top(inner, " : ") {
            Some(p) => {
                args.push(make_type(&inner[..p], lookup, ids, own));
                args.push(make_type(&inner[p + 3..], lookup, ids, own));
            }
            None => args.push(make_type(inner, lookup, ids, own)),
        }
    } else if core.ends_with('>')
        && let Some(lt) = core.find('<')
    {
        base = core[..lt].to_string();
        for a in split_top(&core[lt + 1..core.len() - 1], ',') {
            args.push(make_type(&a, lookup, ids, own));
        }
        if base == "Optional" {
            nullable = true;
        }
    }
    let name = base
        .trim_start_matches("any ")
        .trim_start_matches("some ")
        .trim_start_matches("inout ")
        .trim();
    if !name.is_empty()
        && let Some(usr) = lookup.get(name)
    {
        if usr == TYPE_PARAM {
            tr.origin = Origin::TypeParam;
        } else {
            tr.origin = classify(usr, own);
            tr.target = ids.get(usr).cloned();
        }
    } else if matches!(name, "Any" | "AnyObject") {
        // Standard-library names carry no preciseIdentifier in the declaration fragments.
        tr.origin = Origin::Builtin;
    }
    tr.args = args;
    tr.nullable = Some(nullable);
    tr
}

// ---- symbol assembly ---------------------------------------------------------------------

/// Keeps what has no symbol of its own, as written. Every relationship goes on its source
/// symbol (`swift_relationships`); the graphs' `metadata`/`module`, relationships whose source
/// is not a live symbol and the skipped synthesized symbols go on the first symbol, since the
/// model has no snapshot-level `ext`.
fn keep_raw(
    graphs: &[Graph],
    ids: &BTreeMap<String, String>,
    synth_usrs: &BTreeSet<String>,
    symbols: &mut BTreeMap<String, Symbol>,
) {
    let mut loose: Vec<Value> = vec![];
    let mut synthesized: Vec<Value> = vec![];
    let mut seen = BTreeSet::new();
    for g in graphs {
        for s in &g.symbols {
            if synth_usrs.contains(&s.identifier.precise) && seen.insert(s.raw.to_string()) {
                synthesized.push(s.raw.clone());
            }
        }
        for r in &g.relationships {
            if !seen.insert(r.raw.to_string()) {
                continue;
            }
            match ids.get(&r.source).and_then(|id| symbols.get_mut(id)) {
                Some(sym) => {
                    let list = sym
                        .ext
                        .entry("swift_relationships".into())
                        .or_insert_with(|| json!([]));
                    if let Some(a) = list.as_array_mut() {
                        a.push(r.raw.clone());
                    }
                }
                None => loose.push(r.raw.clone()),
            }
        }
    }
    let Some(first) = symbols.values_mut().next() else {
        return;
    };
    let heads: Vec<Value> = graphs.iter().map(|g| g.raw_head.clone()).collect();
    first.ext.insert("swift_graphs".into(), Value::Array(heads));
    if !loose.is_empty() {
        first
            .ext
            .insert("swift_relationships_unattached".into(), Value::Array(loose));
    }
    if !synthesized.is_empty() {
        first.ext.insert(
            "swift_synthesized_symbols".into(),
            Value::Array(synthesized),
        );
    }
}

fn build_symbol(
    s: &Sym,
    id: &str,
    own: &BTreeSet<String>,
    ids: &BTreeMap<String, String>,
    unresolved: &mut Vec<Unresolved>,
) -> Symbol {
    let last = s.path.last().cloned().unwrap_or_default();
    let name = last.split('(').next().unwrap_or(&last).to_string();
    let text = frag_text(&s.decl);
    let kid = s.kind.identifier.as_str();
    let kind = kind_of(kid, s.path.len() > 1);
    let mut sym = Symbol::new(id, kind, name.clone());
    if kind == Kind::Other {
        unresolved.push(Unresolved {
            symbol: Some(id.into()),
            reason: format!("unmapped symbol kind {kid}"),
        });
    }
    let (vis, extra_mod) = match s.access.as_str() {
        "public" => (Visibility::Public, None),
        "open" => (Visibility::Public, Some("open")),
        "package" => (Visibility::Internal, Some("package")),
        "internal" => (Visibility::Internal, None),
        "fileprivate" => (Visibility::Private, Some("fileprivate")),
        "private" => (Visibility::Private, None),
        _ => (Visibility::Unknown, None),
    };
    sym.visibility = vis;

    let intro = intro_index(s);
    let mut mods: Vec<String> = Vec::new();
    if let Some(m) = extra_mod {
        mods.push(m.into());
    }
    if let Some(i) = intro {
        for f in &s.decl[..i] {
            if f.kind == "keyword" {
                mods.push(f.spelling.clone());
            }
        }
        let intro_sp = s.decl[i].spelling.as_str();
        if intro_sp == "actor" || (intro_sp == "let") {
            mods.push(intro_sp.into());
        }
        if intro_sp == "let" && kid == "swift.var" {
            sym.kind = Kind::Constant;
        }
    }
    if kid.contains(".type.") && !mods.iter().any(|m| m == "static" || m == "class") {
        mods.push("static".into());
    }
    for f in &s.decl {
        if f.kind == "attribute" {
            sym.annotations.push(f.spelling.clone());
        }
    }

    // generics
    let declared: Vec<String> = s
        .decl
        .iter()
        .filter(|f| f.kind == "genericParameter")
        .map(|f| f.spelling.clone())
        .collect();
    let lk = lookup(s);
    if let Some(g) = &s.generics {
        let mut other = Vec::new();
        for c in &g.constraints {
            let is_decl_param = declared.contains(&c.lhs)
                && matches!(c.kind.as_str(), "conformance" | "superclass");
            if !is_decl_param {
                other.push(json!({"kind": c.kind, "lhs": c.lhs, "rhs": c.rhs}));
            }
        }
        for p in &g.parameters {
            if !declared.contains(&p.name) {
                continue;
            }
            let bounds = g
                .constraints
                .iter()
                .filter(|c| {
                    c.lhs == p.name && matches!(c.kind.as_str(), "conformance" | "superclass")
                })
                .map(|c| make_type(&c.rhs, &lk, ids, own))
                .collect();
            sym.type_params.push(TypeParam {
                name: p.name.clone(),
                bounds,
                variance: None,
                default: None,
            });
        }
        if !other.is_empty() {
            sym.ext.insert("constraints".into(), Value::Array(other));
        }
    }
    if let Some(w) = text.find(" where ") {
        sym.ext.insert("where".into(), json!(norm(&text[w + 7..])));
    }

    // callable
    if let Some((params, tail, labels)) = parse_callable_full(s, &text, ids, own) {
        if kid != "swift.enum.case" && kid != "swift.macro" || !params.is_empty() {
            sym.ext.insert("param_labels".into(), json!(labels));
        }
        if tail.is_async {
            mods.push("async".into());
        }
        if tail.rethrows {
            mods.push("rethrows".into());
        }
        if kid == "swift.init" {
            let head = intro
                .map(|i| {
                    let start: usize = s.decl[..=i].iter().map(|f| f.spelling.len()).sum();
                    text[start..].trim_start().chars().next()
                })
                .unwrap_or(None);
            if let Some(c @ ('?' | '!')) = head {
                sym.ext.insert("failable".into(), json!(c.to_string()));
            }
        }
        let has_sig = kid != "swift.enum.case" || !params.is_empty();
        if has_sig {
            sym.signature = Some(Signature {
                params,
                returns: tail.returns,
                throws: tail.throws,
            });
        }
    }
    if kid == "swift.enum.case"
        && let Some(i) = intro
    {
        let start: usize = s.decl[..=i].iter().map(|f| f.spelling.len()).sum();
        if let Some(p) = find_top(&text[start..], " = ") {
            sym.value = Some(norm(&text[start + p + 3..]));
        }
    }
    if matches!(
        kid,
        "swift.property" | "swift.type.property" | "swift.var" | "swift.ivar"
    ) {
        if let Some(t) = property_type(s, &text) {
            sym.ty = Some(make_type(&t, &lk, ids, own));
        }
    } else if kid == "swift.typealias"
        && let Some(p) = find_top(&text, " = ")
    {
        let t = &text[p + 3..];
        let t = t.split(" where ").next().unwrap_or(t);
        sym.ty = Some(make_type(t, &lk, ids, own));
    }

    // deduplicate modifiers, keep order
    let mut seen = BTreeSet::new();
    mods.retain(|m| seen.insert(m.clone()));
    sym.modifiers = mods;

    sym.docs = s.doc.as_ref().map(|d| {
        d.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    });
    sym.internal = s.spi == Some(true) || name.starts_with('_');
    sym.deprecated = deprecation(&s.availability);
    if !s.availability.is_empty() {
        sym.ext
            .insert("availability".into(), Value::Array(s.availability.clone()));
    }
    sym.ext.insert("swift_symbol".into(), s.raw.clone());
    sym.ext.insert("usr".into(), json!(s.identifier.precise));
    sym.ext.insert("swift_kind".into(), json!(kid));
    sym.ext.insert("access_level".into(), json!(s.access));
    sym.ext.insert("declaration".into(), json!(norm(&text)));
    if let Some(e) = &s.ext_info {
        if let Some(m) = &e.module {
            sym.ext.insert("extended_module".into(), json!(m));
        }
        if let Some(t) = &e.type_kind {
            sym.ext.insert("extended_type_kind".into(), json!(t));
        }
    }
    sym
}

fn version(v: &Value) -> Option<String> {
    let major = v.get("major")?.as_u64()?;
    let mut out = major.to_string();
    for k in ["minor", "patch"] {
        if let Some(x) = v.get(k).and_then(Value::as_u64) {
            out.push_str(&format!(".{x}"));
        }
    }
    Some(out)
}

fn deprecation(avail: &[Value]) -> Option<Deprecation> {
    let mut found: Option<Deprecation> = None;
    for a in avail {
        let uncond = a
            .get("isUnconditionallyDeprecated")
            .and_then(Value::as_bool)
            == Some(true);
        let dep = a.get("deprecated").and_then(version);
        let obs = a.get("obsoleted").is_some();
        if !uncond && dep.is_none() && !obs {
            continue;
        }
        let domain = a.get("domain").and_then(Value::as_str).unwrap_or("*");
        let since = dep.map(|v| {
            if domain == "*" {
                v
            } else {
                format!("{domain} {v}")
            }
        });
        let message = a
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                a.get("renamed")
                    .and_then(Value::as_str)
                    .map(|r| format!("renamed to {r}"))
            });
        let d = Deprecation {
            message,
            since,
            for_removal: obs,
        };
        match &mut found {
            None => found = Some(d),
            Some(f) => {
                f.for_removal |= d.for_removal;
                if f.message.is_none() {
                    f.message = d.message;
                }
                if f.since.is_none() {
                    f.since = d.since;
                }
            }
        }
    }
    found
}

/// HTML input ([`adapt_html`]): the pages DocC writes, rendered by a browser (the DocC static
/// site is a script shell; its declarations exist only after the client renderer has run).
///
/// Each symbol page (`.topictitle` with an eyebrow such as `Instance Method`) becomes one symbol.
/// Its path comes from the breadcrumb (`a.parent` items) plus the title, so the module is the
/// first breadcrumb item. The declaration is rebuilt as fragments from the token classes of the
/// rendered `pre.source`, `Conforms To` and `Inherits From` lists become supertype relationships
/// (resolved through the page links when the target is in the input), and a `Required` badge on
/// a protocol member becomes `requirementOf`. The result is a symbol graph with synthetic
/// identifiers (`html:<Module>/<path>`) that goes through [`adapt_many`], so everything the JSON
/// path does (signatures, generics, deprecation, relationships) applies unchanged.
///
/// What HTML cannot give is recorded in `ext["html_gaps"]` on the first symbol; see [`html`].
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let graphs = html::graphs(pages)?;
    let texts: Vec<String> = graphs.iter().map(Value::to_string).collect();
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut snap = adapt_many(&refs)?;
    snap.source = SourceInfo {
        tool: "docc-html".into(),
        tool_version: None,
        format_version: None,
    };
    html::finish(&mut snap);
    Ok(snap)
}

mod html {
    use super::*;
    use scraper::{ElementRef, Html, Selector, node::Node};
    use std::collections::{BTreeMap, BTreeSet};

    /// What the rendered pages cannot say, attached to the first symbol as `ext["html_gaps"]`.
    const GAPS: &[&str] = &[
        "usr: pages carry no USRs; ids and identifiers are html keys (Module/Path/member)",
        "type references: no preciseIdentifier, so cross-module type origins are by name only",
        "access level: DocC pages document public symbols; accessLevel is inferred as public",
        "attributes: only those DocC renders (@frozen, @discardableResult); @inlinable and @_spi are absent",
        "default implementations: not in the declaration or relationships (only a section link)",
        "docs: rendered prose only; markdown and code spans are flattened, parameter docs dropped",
        "deprecation message: not read; the badge alone marks a symbol unconditionally deprecated",
        "requirement-of: the Required badge only; the protocol is the parent page",
    ];

    /// A rendered page that documents a module or a symbol.
    struct Page {
        /// Canonical names: the module, the breadcrumb, then the title.
        path: Vec<String>,
        /// `module`, or a `swift.*` kind from the eyebrow.
        kind: &'static str,
        /// Lowercase path of the canonical URL (`documentation/` onward), used to match links.
        url: String,
        decl: Vec<Value>,
        availability: Vec<Value>,
        requirement: Option<&'static str>,
        docs: String,
        /// (relationship kind, link to an input page if any, text as shown).
        supers: Vec<(&'static str, Option<String>, String)>,
    }

    fn sel(s: &str) -> Selector {
        Selector::parse(s).expect("static selector")
    }

    fn text_of(e: ElementRef) -> String {
        norm(&e.text().collect::<String>())
    }

    /// Lowercase path below `documentation/` for a DocC URL or href (percent-decoded).
    fn url_key(url: &str) -> Option<String> {
        let (_, tail) = url.split_once("/documentation/")?;
        let tail = tail.split(['?', '#']).next().unwrap_or(tail);
        Some(pct_decode(tail.trim_matches('/')).to_lowercase())
    }

    fn pct_decode(s: &str) -> String {
        let b = s.as_bytes();
        let mut out = Vec::with_capacity(b.len());
        let mut i = 0;
        while i < b.len() {
            let hex = (b[i] == b'%' && i + 2 < b.len())
                .then(|| std::str::from_utf8(&b[i + 1..i + 3]).ok())
                .flatten()
                .and_then(|h| u8::from_str_radix(h, 16).ok());
            match hex {
                Some(v) => {
                    out.push(v);
                    i += 3;
                }
                None => {
                    out.push(b[i]);
                    i += 1;
                }
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    /// The `swift.*` kind for a DocC eyebrow, or `None` for pages that are not symbols
    /// (API collections, articles).
    fn kind_for(eyebrow: &str, has_parent: bool, decl: &str) -> Option<&'static str> {
        Some(match eyebrow {
            "Framework" => "module",
            "Structure" => "swift.struct",
            "Class" | "Actor" => "swift.class",
            "Enumeration" => "swift.enum",
            "Protocol" => "swift.protocol",
            "Case" => "swift.enum.case",
            "Associated Type" => "swift.associatedtype",
            "Type Alias" => "swift.typealias",
            "Initializer" => "swift.init",
            "Instance Method" => "swift.method",
            "Type Method" => "swift.type.method",
            "Instance Property" => "swift.property",
            "Type Property" => "swift.type.property",
            "Instance Subscript" => "swift.subscript",
            "Type Subscript" => "swift.type.subscript",
            "Function" => "swift.func",
            "Operator" if !has_parent => "swift.func.op",
            "Operator" if decl.split_whitespace().any(|w| w == "static") => "swift.type.method",
            "Operator" => "swift.method",
            "Global Variable" | "Variable" | "Constant" | "Global Constant" => "swift.var",
            "Macro" => "swift.macro",
            _ => return None,
        })
    }

    /// Declaration fragments from the token classes DocC puts on the rendered code.
    fn fragments(e: ElementRef, out: &mut Vec<Value>) {
        for child in e.children() {
            match child.value() {
                Node::Text(t) => push(out, "text", &t.text.to_string()),
                Node::Element(_) => {
                    let Some(c) = ElementRef::wrap(child) else {
                        continue;
                    };
                    let class = c.value().attr("class").unwrap_or("");
                    match token_kind(class) {
                        Some(k) => push(out, k, &c.text().collect::<String>()),
                        None => fragments(c, out),
                    }
                }
                _ => {}
            }
        }
    }

    fn token_kind(class: &str) -> Option<&'static str> {
        let known = class.split_whitespace().find_map(|c| match c {
            "token-keyword" => Some("keyword"),
            "token-identifier" => Some("identifier"),
            "token-externalParam" => Some("externalParam"),
            "token-internalParam" => Some("internalParam"),
            "token-genericParameter" => Some("genericParameter"),
            "token-attribute" => Some("attribute"),
            "type-identifier-link" | "token-typeIdentifier" => Some("typeIdentifier"),
            _ => None,
        });
        known.or_else(|| class.contains("token-").then_some("text"))
    }

    fn push(out: &mut Vec<Value>, kind: &str, spelling: &str) {
        if !spelling.is_empty() {
            out.push(json!({"kind": kind, "spelling": spelling}));
        }
    }

    /// `macOS 12.0+` becomes an availability entry; anything else is skipped.
    fn platform(text: &str) -> Option<Value> {
        let (domain, rest) = text.split_once(' ')?;
        let version: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let mut parts = version.split('.').map(|p| p.parse::<u64>().ok());
        let major = parts.next()??;
        let minor = parts.next().flatten().unwrap_or(0);
        Some(json!({"domain": domain, "introduced": {"major": major, "minor": minor}}))
    }

    fn parse_page(src: &str) -> Option<Page> {
        let doc = Html::parse_document(src);
        let eyebrow = doc
            .select(&sel(".topictitle .eyebrow"))
            .next()
            .map(text_of)?;
        let title = doc
            .select(&sel(".topictitle h1.title"))
            .next()
            .map(text_of)?;
        let url = doc
            .select(&sel("meta[property='og:url']"))
            .next()
            .and_then(|m| m.value().attr("content"))
            .and_then(url_key)?;
        let ancestors: Vec<String> = doc
            .select(&sel(".hierarchy-item a.parent"))
            .map(text_of)
            .collect();
        // Cases and members are titled with their container (`Mode.fast`); the path has the
        // member's own name, so the container prefix goes.
        let containers = ancestors.iter().skip(1).cloned().collect::<Vec<_>>();
        let own = [
            containers.join("."),
            containers.last().cloned().unwrap_or_default(),
        ]
        .iter()
        .filter(|p| !p.is_empty())
        .find_map(|p| title.strip_prefix(&format!("{p}.")))
        .map(str::to_string)
        .unwrap_or(title);
        let mut path = ancestors;
        path.push(own);

        let decl_el = doc
            .select(&sel("section.declaration pre.source code"))
            .next();
        let mut decl = Vec::new();
        if let Some(c) = decl_el {
            fragments(c, &mut decl);
        }
        let decl_text = decl
            .iter()
            .filter_map(|f| f.get("spelling").and_then(Value::as_str))
            .collect::<String>();
        let kind = kind_for(&eyebrow, path.len() > 1, &decl_text)?;

        let mut availability: Vec<Value> = doc
            .select(&sel(".availability .platform"))
            .filter_map(|p| platform(&text_of(p)))
            .collect();
        // The page's own badge follows its current breadcrumb item; the topic list has badges too.
        let deprecated = doc
            .select(&sel(".current ~ .badge-deprecated"))
            .next()
            .is_some();
        if deprecated {
            availability.push(json!({"domain": "*", "isUnconditionallyDeprecated": true}));
        }
        let requirement = doc
            .select(&sel(".requirement-metadata strong"))
            .next()
            .map(text_of)
            .and_then(|t| match t.as_str() {
                "Required" => Some("requirementOf"),
                "Optional" => Some("optionalRequirementOf"),
                _ => None,
            });

        let mut docs: Vec<String> = doc
            .select(&sel(".abstract"))
            .next()
            .map(text_of)
            .into_iter()
            .collect();
        for p in doc.select(&sel(".primary-content .content p")) {
            let inside_list = p
                .ancestors()
                .filter_map(ElementRef::wrap)
                .any(|a| matches!(a.value().name(), "dl" | "aside"));
            if !inside_list {
                docs.push(text_of(p));
            }
        }

        let mut supers = Vec::new();
        for section in doc.select(&sel(".contenttable-section")) {
            let Some(title) = section.select(&sel("h3.contenttable-title")).next() else {
                continue;
            };
            let rel = match text_of(title).as_str() {
                "Conforms To" => "conformsTo",
                "Inherits From" => "inheritsFrom",
                _ => continue,
            };
            for item in section.select(&sel("li.relationships-item")) {
                let link = item
                    .select(&sel("a"))
                    .next()
                    .and_then(|a| a.value().attr("href"))
                    .and_then(url_key);
                supers.push((rel, link, text_of(item)));
            }
        }

        Some(Page {
            path,
            kind,
            url,
            decl,
            availability,
            requirement,
            docs: docs
                .iter()
                .filter(|d| !d.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
            supers,
        })
    }

    /// One symbol graph per module, in the shape `adapt_many` reads.
    pub(super) fn graphs(pages: &[&str]) -> Result<Vec<Value>> {
        let parsed: Vec<Page> = pages.iter().filter_map(|p| parse_page(p)).collect();
        // Canonical key per lowercase URL, so links resolve to the page they name.
        let mut by_url: BTreeMap<String, String> = BTreeMap::new();
        let mut keys: BTreeMap<String, &Page> = BTreeMap::new();
        for p in &parsed {
            let key = p.path.join("/");
            by_url.entry(p.url.clone()).or_insert_with(|| key.clone());
            keys.entry(key).or_insert(p);
        }
        let symbol_keys: BTreeSet<&String> = keys
            .iter()
            .filter(|(_, p)| p.kind != "module")
            .map(|(k, _)| k)
            .collect();
        if parsed.is_empty() {
            bail!("no DocC pages among the inputs (rendered documentation/<module>/... pages)");
        }

        let usr = |key: &str| format!("html:{key}");
        // A module with no public API renders only its module page: it is an empty graph, not an error.
        let mut per_module: BTreeMap<String, (Vec<Value>, Vec<Value>)> = BTreeMap::new();
        for p in parsed.iter().filter(|p| p.kind == "module") {
            per_module.entry(p.path[0].clone()).or_default();
        }
        for (key, p) in &keys {
            if p.kind == "module" {
                continue;
            }
            let module = p.path[0].clone();
            let mut rels = Vec::new();
            if p.path.len() > 2 {
                let parent = p.path[..p.path.len() - 1].join("/");
                if symbol_keys.contains(&parent) {
                    rels.push(
                        json!({"kind": "memberOf", "source": usr(key), "target": usr(&parent)}),
                    );
                    if let Some(req) = p.requirement {
                        rels.push(json!({"kind": req, "source": usr(key), "target": usr(&parent)}));
                    }
                }
            }
            for (rel, link, text) in &p.supers {
                let resolved = link.as_ref().and_then(|l| by_url.get(l));
                match resolved {
                    Some(target) => {
                        rels.push(json!({"kind": rel, "source": usr(key), "target": usr(target)}))
                    }
                    None => rels.push(json!({
                        "kind": rel, "source": usr(key), "target": usr(text), "targetFallback": text
                    })),
                }
            }
            let mut sym = json!({
                "kind": {"identifier": p.kind},
                "identifier": {"precise": usr(key)},
                "pathComponents": p.path[1..],
                "accessLevel": "public",
                "declarationFragments": p.decl,
                "availability": p.availability,
            });
            if let Some(generics) = generics(&p.decl) {
                sym["swiftGenerics"] = generics;
            }
            if !p.docs.is_empty() {
                sym["docComment"] = json!({"lines": p.docs.lines().map(|l| json!({"text": l})).collect::<Vec<_>>()});
            }
            let entry = per_module.entry(module).or_default();
            entry.0.push(sym);
            entry.1.extend(rels);
        }
        Ok(per_module
            .into_iter()
            .map(|(module, (symbols, relationships))| {
                json!({
                    "metadata": {"formatVersion": {"major": 0, "minor": 6, "patch": 0}, "generator": "docc-html"},
                    "module": {"name": module, "platform": {}},
                    "symbols": symbols,
                    "relationships": relationships,
                })
            })
            .collect())
    }

    /// `swiftGenerics` from the rendered declaration: the generic parameter tokens (`<T, U>`) and
    /// the `where` clause, which DocC writes in full (`where T : Hashable`, `where T == U`).
    fn generics(decl: &[Value]) -> Option<Value> {
        let mut names: Vec<&str> = Vec::new();
        for f in decl.iter().filter(|f| f["kind"] == "genericParameter") {
            let name = f["spelling"].as_str().unwrap_or_default();
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let text: String = decl.iter().filter_map(|f| f["spelling"].as_str()).collect();
        let constraints: Vec<Value> = text
            .split_once(" where ")
            .map(|(_, clause)| clause.split(", ").filter_map(constraint).collect())
            .unwrap_or_default();
        if names.is_empty() && constraints.is_empty() {
            return None;
        }
        let parameters: Vec<Value> = names
            .iter()
            .enumerate()
            .map(|(i, n)| json!({"name": n, "index": i, "depth": 0}))
            .collect();
        Some(json!({"parameters": parameters, "constraints": constraints}))
    }

    /// `T : Hashable` is a conformance, `T == U` a same-type requirement.
    fn constraint(text: &str) -> Option<Value> {
        let (kind, lhs, rhs) = match text.split_once(" == ") {
            Some((l, r)) => ("sameType", l, r),
            None => {
                let (l, r) = text.split_once(" : ")?;
                ("conformance", l, r)
            }
        };
        Some(json!({"kind": kind, "lhs": lhs.trim(), "rhs": rhs.trim()}))
    }

    /// Turns the HTML-only facts into ext entries: the synthetic identifier becomes `html_key`
    /// (there is no USR), and the gap list goes on the first symbol.
    pub(super) fn finish(snap: &mut Snapshot) {
        for sym in &mut snap.symbols {
            if let Some(usr) = sym.ext.remove("usr") {
                let key = usr.as_str().unwrap_or_default().trim_start_matches("html:");
                sym.ext.insert("html_key".into(), json!(key));
            }
        }
        if let Some(first) = snap.symbols.first_mut() {
            first.ext.insert("html_gaps".into(), json!(GAPS));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPOSE: &str = include_str!(
        "../../../languages/swift/fixtures/samples/TestcontainersCompose.symbols.json"
    );
    const CORE: &str = include_str!(
        "../../../languages/swift/fixtures/samples/TestcontainersCore.symbols.trimmed.json"
    );
    const LEAKDEMO: &str = include_str!("../../../languages/swift/fixtures/samples/leakdemo.json");

    fn find<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
    }

    #[test]
    fn raw_symbols_relationships_and_module_are_kept_in_ext() {
        let s = adapt(LEAKDEMO).unwrap();
        let raw: Value = serde_json::from_str(LEAKDEMO).unwrap();
        let first = &s.symbols[0];
        assert_eq!(first.ext["swift_graphs"][0]["module"], raw["module"]);
        let sym = s
            .symbols
            .iter()
            .find(|x| x.ext["swift_symbol"]["kind"]["displayName"] == "Structure")
            .unwrap();
        assert!(sym.ext["swift_symbol"]["location"]["position"]["line"].is_number());
        assert!(
            s.symbols
                .iter()
                .any(|x| x.ext.contains_key("swift_relationships"))
        );
    }

    #[test]
    fn compose_counts_and_header() {
        let s = adapt(COMPOSE).unwrap();
        assert_eq!(s.language, "swift");
        assert_eq!(s.package, "TestcontainersCompose");
        assert_eq!(s.source.format_version.as_deref(), Some("0.6.0"));
        assert_eq!(s.symbols.len(), 65);
        assert!(s.unresolved.is_empty());
        let count = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
        assert_eq!(count(Kind::Class), 2);
        assert_eq!(count(Kind::Struct), 1);
        assert_eq!(count(Kind::Enum), 2);
        assert_eq!(count(Kind::EnumCase), 5);
        assert_eq!(count(Kind::Constructor), 5);
        assert_eq!(count(Kind::Property), 29);
        assert_eq!(count(Kind::Method), 21);
        let ids: Vec<&str> = s.symbols.iter().map(|x| x.id.as_str()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
        assert!(
            s.symbols
                .iter()
                .all(|x| !x.ext["usr"].as_str().unwrap().is_empty())
        );
        assert!(s.symbols.iter().all(|x| !x.id.starts_with("s:")));
    }

    #[test]
    fn core_counts() {
        let s = adapt(CORE).unwrap();
        assert_eq!(s.package, "TestcontainersCore");
        assert_eq!(s.symbols.len(), 60);
        assert_eq!(
            s.symbols
                .iter()
                .filter(|x| x.kind == Kind::Function)
                .count(),
            4
        );
        assert_eq!(
            s.symbols
                .iter()
                .filter(|x| x.kind == Kind::Constant)
                .count(),
            1
        );
        assert_eq!(
            s.symbols
                .iter()
                .filter(|x| x.kind == Kind::EnumCase)
                .count(),
            8
        );
    }

    fn all_type_refs(s: &Snapshot) -> Vec<&TypeRef> {
        let mut out = Vec::new();
        for sym in &s.symbols {
            out.extend(sym.ty.iter());
            out.extend(sym.supertypes.iter().map(|t| &t.ty));
            if let Some(sig) = &sym.signature {
                out.extend(sig.params.iter().filter_map(|p| p.ty.as_ref()));
                out.extend(sig.returns.iter());
                out.extend(sig.throws.iter());
            }
        }
        out
    }

    #[test]
    fn sibling_module_refs_are_not_external_when_analysed_together() {
        let single = adapt(COMPOSE).unwrap();
        assert!(all_type_refs(&single).iter().any(|t| {
            t.text == "TestcontainersCore.WaitStrategyTarget" && t.origin == Origin::External
        }));
        let both = adapt_many(&[COMPOSE, CORE]).unwrap();
        let refs = all_type_refs(&both);
        assert!(refs.iter().all(|t| t.origin != Origin::External));
        let wait = refs
            .iter()
            .find(|t| t.text == "TestcontainersCore.WaitStrategyTarget")
            .unwrap();
        assert_eq!(
            (wait.origin, wait.target.as_deref()),
            (Origin::Internal, None)
        );
        let conn = refs.iter().find(|t| t.text == "ConnectionMode?").unwrap();
        assert_eq!(
            conn.target.as_deref(),
            Some("TestcontainersCore.ConnectionMode")
        );
    }

    #[test]
    fn classify_follows_the_analysed_module_set() {
        let own: BTreeSet<String> = ["Mine", "Sibling"].iter().map(|m| m.to_string()).collect();
        assert_eq!(classify("s:4Mine3FooV", &own), Origin::Internal);
        assert_eq!(classify("s:7Sibling3BarV", &own), Origin::Internal);
        assert_eq!(classify("s:3Dep7HeadersV", &own), Origin::External);
        assert_eq!(classify("s:5Swift6StringV", &own), Origin::Builtin);
        assert_eq!(classify("s:SS", &own), Origin::Builtin);
        assert_eq!(classify("c:objc(cs)NSObject", &own), Origin::External);
    }

    #[test]
    fn leak_demo_internal_by_convention_type_is_exposed() {
        let s = adapt(LEAKDEMO).unwrap();
        assert_eq!(s.package, "DemoLib");
        let internals = find(&s, "DemoLib._Internals");
        assert_eq!(internals.visibility, Visibility::Public);
        assert!(internals.internal);
        let ret = find(&s, "DemoLib.Client.peek()")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!(
            (ret.text.as_str(), ret.origin, ret.target.as_deref()),
            ("_Internals", Origin::Internal, Some("DemoLib._Internals"))
        );
    }

    #[test]
    fn leak_demo_dependency_type_is_external() {
        let s = adapt(LEAKDEMO).unwrap();
        let ret = find(&s, "DemoLib.Client.headers()")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!(
            (ret.text.as_str(), ret.origin, ret.target.clone()),
            ("Headers", Origin::External, None)
        );
        assert!(s.symbols.iter().all(|x| !x.id.contains("Headers")));
    }

    #[test]
    fn leak_demo_transport_is_exposed() {
        let s = adapt(LEAKDEMO).unwrap();
        assert_eq!(find(&s, "DemoLib.Transport").kind, Kind::Protocol);
        let init = find(&s, "DemoLib.Client.init(transport:)");
        let param = &init.signature.as_ref().unwrap().params[0];
        let ty = param.ty.as_ref().unwrap();
        assert_eq!(
            (ty.origin, ty.target.as_deref()),
            (Origin::Internal, Some("DemoLib.Transport"))
        );
    }

    #[test]
    fn leak_demo_internal_level_symbols_are_kept() {
        let s = adapt(LEAKDEMO).unwrap();
        assert_eq!(find(&s, "DemoLib.Cache").visibility, Visibility::Internal);
        assert_eq!(find(&s, "DemoLib.Response").visibility, Visibility::Public);
    }

    #[test]
    fn type_fully_checked() {
        let s = adapt(COMPOSE).unwrap();
        let t = find(&s, "TestcontainersCompose.ComposeContainer");
        assert_eq!(t.kind, Kind::Class);
        assert_eq!(t.name, "ComposeContainer");
        assert_eq!(t.parent, None);
        assert_eq!(t.visibility, Visibility::Public);
        assert!(t.signature.is_none());
        assert_eq!(t.supertypes.len(), 1);
        assert_eq!(t.supertypes[0].relation, "conforms");
        assert_eq!(
            t.supertypes[0].ty.text,
            "TestcontainersCore.WaitStrategyTarget"
        );
        assert_eq!(t.supertypes[0].ty.origin, Origin::External);
        assert!(t.docs.is_some());
        assert_eq!(t.ext["swift_kind"], "swift.class");
        assert!(
            t.ext["usr"]
                .as_str()
                .unwrap()
                .starts_with("s:21TestcontainersCompose")
        );
        assert!(
            t.ext["declaration"]
                .as_str()
                .unwrap()
                .contains("class ComposeContainer")
        );
        assert!(!t.ext.contains_key("container"));
    }

    #[test]
    fn function_with_labels_defaults_and_throws() {
        let s = adapt(COMPOSE).unwrap();
        let f = find(
            &s,
            "TestcontainersCompose.ComposeContainer.publisher(byPort:byHost:preferIpVersion:)",
        );
        assert_eq!(f.kind, Kind::Method);
        assert_eq!(
            f.parent.as_deref(),
            Some("TestcontainersCompose.ComposeContainer")
        );
        assert_eq!(
            f.ext["param_labels"],
            json!(["byPort", "byHost", "preferIpVersion"])
        );
        let sig = f.signature.as_ref().unwrap();
        let got: Vec<(&str, Option<&str>, Option<&str>, ParamKind)> = sig
            .params
            .iter()
            .map(|p| {
                (
                    p.name.as_str(),
                    p.ty.as_ref().map(|t| t.text.as_str()),
                    p.default.as_deref(),
                    p.kind,
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![
                ("byPort", Some("Int?"), Some("nil"), ParamKind::KeywordOnly),
                (
                    "byHost",
                    Some("String?"),
                    Some("nil"),
                    ParamKind::KeywordOnly
                ),
                (
                    "preferIpVersion",
                    Some("IpVersion"),
                    Some(".ipv4"),
                    ParamKind::KeywordOnly
                ),
            ]
        );
        assert!(sig.params.iter().all(|p| p.optional));
        let ip = sig.params[2].ty.as_ref().unwrap();
        assert_eq!(ip.origin, Origin::Internal);
        assert_eq!(
            ip.target.as_deref(),
            Some("TestcontainersCompose.IpVersion")
        );
        let ret = sig.returns.as_ref().unwrap();
        assert_eq!(ret.text, "PublishedPortModel");
        assert_eq!(
            ret.target.as_deref(),
            Some("TestcontainersCompose.PublishedPortModel")
        );
        assert_eq!(sig.throws.len(), 1);
        assert_eq!(sig.params[0].ty.as_ref().unwrap().nullable, Some(true));
        assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
    }

    #[test]
    fn async_generic_static_closure() {
        let s = adapt(COMPOSE).unwrap();
        let f = find(&s, "TestcontainersCompose.DockerCompose.use(_:_:)");
        assert_eq!(f.modifiers, vec!["static", "async"]);
        assert_eq!(f.type_params.len(), 1);
        assert_eq!(f.type_params[0].name, "T");
        assert_eq!(f.ext["param_labels"], json!(["_", "_"]));
        let sig = f.signature.as_ref().unwrap();
        assert_eq!(sig.params[0].kind, ParamKind::PositionalOnly);
        assert_eq!(sig.params[1].kind, ParamKind::Block);
        assert_eq!(sig.params[1].name, "fn");
        assert_eq!(
            sig.params[1].ty.as_ref().unwrap().text,
            "(DockerCompose) async throws -> T"
        );
        assert_eq!(sig.returns.as_ref().unwrap().text, "T");
    }

    #[test]
    fn internal_name_differs_from_label() {
        let s = adapt(COMPOSE).unwrap();
        let f = find(
            &s,
            "TestcontainersCompose.DockerCompose.container(_:includeAll:)",
        );
        let sig = f.signature.as_ref().unwrap();
        assert_eq!(sig.params[0].name, "serviceName");
        assert_eq!(f.ext["param_labels"], json!(["_", "includeAll"]));
    }

    #[test]
    fn properties_cases_and_inits() {
        let s = adapt(COMPOSE).unwrap();
        let p = find(&s, "TestcontainersCompose.ComposeContainer.exitCode");
        assert_eq!(p.kind, Kind::Property);
        assert_eq!(p.modifiers, vec!["let"]);
        assert_eq!(p.ty.as_ref().unwrap().text, "Int?");
        let c = find(
            &s,
            "TestcontainersCompose.ComposeError.processError(_:_:_:)",
        );
        assert_eq!(c.kind, Kind::EnumCase);
        assert_eq!(c.signature.as_ref().unwrap().params.len(), 3);
        let e = find(&s, "TestcontainersCompose.IpVersion.ipv4");
        assert!(e.signature.is_none());
        let i = find(&s, "TestcontainersCompose.PublishedPortModel.init(from:)");
        assert_eq!(i.kind, Kind::Constructor);
        assert_eq!(
            i.signature.as_ref().unwrap().params[0]
                .ty
                .as_ref()
                .unwrap()
                .text,
            "[String : Any]"
        );
        assert_eq!(
            i.signature.as_ref().unwrap().params[0]
                .ty
                .as_ref()
                .unwrap()
                .args
                .len(),
            2
        );
    }

    #[test]
    fn conformances() {
        let s = adapt(CORE).unwrap();
        let e = find(&s, "TestcontainersCore.AuthParseError");
        let names: Vec<&str> = e.supertypes.iter().map(|t| t.ty.text.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "Swift.CustomStringConvertible",
                "Swift.Error",
                "Swift.Sendable",
                "Swift.SendableMetatype"
            ]
        );
        assert!(
            e.supertypes
                .iter()
                .all(|t| t.ty.origin == Origin::Builtin && t.relation == "conforms")
        );
        let c = find(&s, "TestcontainersCore.DockerContainer");
        assert!(
            c.supertypes
                .iter()
                .any(|t| t.ty.text == "TestcontainersCore.WaitStrategyTarget"
                    && t.ty.origin == Origin::Internal)
        );
    }

    #[test]
    fn top_level_functions_and_constants() {
        let s = adapt(CORE).unwrap();
        let f = find(&s, "TestcontainersCore.parseDockerAuthConfig(_:)");
        assert_eq!(f.kind, Kind::Function);
        assert_eq!(f.parent, None);
        let sig = f.signature.as_ref().unwrap();
        assert_eq!(sig.returns.as_ref().unwrap().text, "[DockerAuthInfo]?");
        assert_eq!(sig.throws.len(), 1);
        let c = find(&s, "TestcontainersCore.testcontainersConfig");
        assert_eq!(c.kind, Kind::Constant);
        assert_eq!(c.ty.as_ref().unwrap().text, "TestcontainersConfiguration");
        assert_eq!(c.ty.as_ref().unwrap().origin, Origin::Internal);
    }

    #[test]
    fn location_is_ignored() {
        let mut s = adapt(CORE).unwrap();
        for sym in &mut s.symbols {
            assert!(sym.ext["swift_symbol"]["location"]["uri"].is_string());
            sym.ext.clear();
        }
        let json = serde_json::to_string(&s).unwrap();
        assert!(!json.contains("file://"));
    }

    #[test]
    fn output_is_deterministic() {
        assert_eq!(adapt(CORE).unwrap(), adapt(CORE).unwrap());
    }

    const EXT_GRAPH: &str = r#"{
      "metadata":{"formatVersion":{"major":0,"minor":6,"patch":0},"generator":"x"},
      "module":{"name":"TestcontainersCompose"},
      "symbols":[
        {"kind":{"identifier":"swift.method"},"identifier":{"precise":"s:ext1"},
         "pathComponents":["String","shout()"],"accessLevel":"public",
         "swiftExtension":{"extendedModule":"Swift","typeKind":"swift.struct"},
         "declarationFragments":[{"kind":"keyword","spelling":"func"},{"kind":"text","spelling":" "},
           {"kind":"identifier","spelling":"shout"},{"kind":"text","spelling":"() -> "},
           {"kind":"typeIdentifier","spelling":"String","preciseIdentifier":"s:SS"}],
         "availability":[{"domain":"iOS","introduced":{"major":13},"deprecated":{"major":15,"minor":1},
           "message":"use loud()","obsoleted":{"major":17}}]},
        {"kind":{"identifier":"swift.property"},"identifier":{"precise":"s:synth::SYNTHESIZED::x"},
         "pathComponents":["String","hashValue"],"accessLevel":"public","declarationFragments":[]}
      ],
      "relationships":[
        {"kind":"memberOf","source":"s:ext1","target":"s:SS"},
        {"kind":"memberOf","source":"s:synth::SYNTHESIZED::x","target":"s:SS"}
      ]}"#;

    /// `Box<T>` with a member returning `T`, one returning a package type the input leaves
    /// out, and one returning `Any` (no precise id in the declaration fragments).
    const GENERIC_MEMBER: &str = r#"{"module":{"name":"Demo"},"symbols":[
      {"kind":{"identifier":"swift.struct"},"identifier":{"precise":"s:4Demo3BoxV"},
       "pathComponents":["Box"],"accessLevel":"public",
       "declarationFragments":[{"kind":"keyword","spelling":"struct"},{"kind":"text","spelling":" "},
         {"kind":"identifier","spelling":"Box"}],
       "swiftGenerics":{"parameters":[{"name":"T","index":0,"depth":0}],"constraints":[]}},
      {"kind":{"identifier":"swift.method"},"identifier":{"precise":"s:4Demo3BoxV3get"},
       "pathComponents":["Box","get()"],"accessLevel":"public",
       "declarationFragments":[{"kind":"keyword","spelling":"func"},{"kind":"text","spelling":" "},
         {"kind":"identifier","spelling":"get"},{"kind":"text","spelling":"() -> "},
         {"kind":"typeIdentifier","spelling":"T"}]},
      {"kind":{"identifier":"swift.method"},"identifier":{"precise":"s:4Demo3BoxV4peek"},
       "pathComponents":["Box","peek()"],"accessLevel":"public",
       "declarationFragments":[{"kind":"keyword","spelling":"func"},{"kind":"text","spelling":" "},
         {"kind":"identifier","spelling":"peek"},{"kind":"text","spelling":"() -> "},
         {"kind":"typeIdentifier","spelling":"Missing","preciseIdentifier":"s:4Demo7MissingV"}]},
      {"kind":{"identifier":"swift.method"},"identifier":{"precise":"s:4Demo3BoxV5anyOf"},
       "pathComponents":["Box","anyOf()"],"accessLevel":"public",
       "declarationFragments":[{"kind":"keyword","spelling":"func"},{"kind":"text","spelling":" "},
         {"kind":"identifier","spelling":"anyOf"},{"kind":"text","spelling":"() -> "},
         {"kind":"typeIdentifier","spelling":"Any"}]}
      ],"relationships":[
      {"kind":"memberOf","source":"s:4Demo3BoxV3get","target":"s:4Demo3BoxV"},
      {"kind":"memberOf","source":"s:4Demo3BoxV4peek","target":"s:4Demo3BoxV"},
      {"kind":"memberOf","source":"s:4Demo3BoxV5anyOf","target":"s:4Demo3BoxV"}]}"#;

    #[test]
    fn generic_parameters_in_scope_are_type_param() {
        let s = adapt(COMPOSE).unwrap();
        let ret = find(&s, "TestcontainersCompose.DockerCompose.use(_:_:)")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!(
            (ret.text.as_str(), ret.origin, ret.target),
            ("T", Origin::TypeParam, None)
        );
        let s = adapt(GENERIC_MEMBER).unwrap();
        let get = find(&s, "Demo.Box.get()")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!((get.origin, get.target), (Origin::TypeParam, None));
    }

    #[test]
    fn package_type_missing_from_input_is_internal_without_target() {
        let s = adapt(GENERIC_MEMBER).unwrap();
        let peek = find(&s, "Demo.Box.peek()")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!(
            (peek.text.as_str(), peek.origin, peek.target),
            ("Missing", Origin::Internal, None)
        );
        let any = find(&s, "Demo.Box.anyOf()")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!(any.origin, Origin::Builtin);
    }

    #[test]
    fn adapt_many_merges_extension_graph() {
        let s = adapt_many(&[COMPOSE, EXT_GRAPH]).unwrap();
        assert_eq!(s.package, "TestcontainersCompose");
        assert_eq!(s.symbols.len(), 66);
        let m = find(&s, "Swift.String.shout()");
        assert_eq!(m.parent, None);
        assert_eq!(m.ext["container"], "Swift.String");
        assert_eq!(m.ext["extended_module"], "Swift");
        assert_eq!(
            m.signature.as_ref().unwrap().returns.as_ref().unwrap().text,
            "String"
        );
        assert!(
            s.unresolved
                .iter()
                .any(|u| u.reason.contains("skipped 1 synthesized"))
        );
        assert!(s.symbols.iter().all(|x| !x.id.contains("hashValue")));
        let again = adapt_many(&[COMPOSE, EXT_GRAPH, EXT_GRAPH]).unwrap();
        assert_eq!(again.symbols.len(), 66);
    }

    #[test]
    fn deprecation_from_availability() {
        let s = adapt(EXT_GRAPH).unwrap();
        let d = find(&s, "Swift.String.shout()").deprecated.clone().unwrap();
        assert_eq!(d.message.as_deref(), Some("use loud()"));
        assert_eq!(d.since.as_deref(), Some("iOS 15.1"));
        assert!(d.for_removal);
        assert!(
            find(&s, "Swift.String.shout()")
                .ext
                .contains_key("availability")
        );
        let c = adapt(COMPOSE).unwrap();
        assert!(c.symbols.iter().all(|x| x.deprecated.is_none()));
    }

    #[test]
    fn many_merges_two_modules_deterministically() {
        let a = adapt_many(&[COMPOSE, CORE]).unwrap();
        let b = adapt_many(&[COMPOSE, CORE]).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.symbols.len(), 125);
    }

    #[test]
    fn malformed_input_errors() {
        assert!(adapt("not json").is_err());
        assert!(adapt("{}").is_err());
        assert!(adapt_many(&[]).is_err());
        let bad_version = r#"{"metadata":{"formatVersion":{"major":1,"minor":0,"patch":0}},
            "module":{"name":"M"},"symbols":[]}"#;
        assert!(
            adapt(bad_version)
                .unwrap_err()
                .to_string()
                .contains("major version")
        );
    }

    #[test]
    fn unknown_fields_are_tolerated() {
        let g = r#"{"metadata":{"formatVersion":{"major":0,"minor":9,"patch":0},"extra":1},
            "module":{"name":"M","platform":{}},"symbols":[],"relationships":[],"newField":true}"#;
        let s = adapt(g).unwrap();
        assert!(s.symbols.is_empty());
        assert_eq!(s.source.format_version.as_deref(), Some("0.9.0"));
    }

    /// A rendered DocC page: breadcrumb `crumbs`, eyebrow, title, the badge after the title, and
    /// `body` (the content of `<main>` after the title block).
    fn docc_page(
        url: &str,
        crumbs: &[&str],
        eyebrow: &str,
        title: &str,
        badge: &str,
        body: &str,
    ) -> String {
        let items: String = crumbs
            .iter()
            .map(|c| {
                format!(
                    r#"<li class="nav-menu-item hierarchy-item"><a class="parent item" href="/documentation/x">{c}</a></li>"#
                )
            })
            .collect();
        format!(
            r#"<html><head><meta property="og:url" content="https://docs.example/documentation/{url}/"></head><body><main><ul>{items}<li class="nav-menu-item hierarchy-item"><span class="current item">{title}</span>{badge}</li></ul><div class="topictitle"><span class="eyebrow">{eyebrow}</span><h1 class="title"><span>{title}</span></h1></div>{body}</main></body></html>"#
        )
    }

    fn html_decl(tokens: &str) -> String {
        format!(
            r#"<section class="declaration"><pre class="source"><code>{tokens}</code></pre></section>"#
        )
    }

    const GREET_TOKENS: &str = r#"<span class="token-keyword">func</span> <span class="token-identifier">greet</span>(<span class="token-externalParam">_</span> <span class="token-internalParam">other</span>: <span class="type-identifier-link"><span>String</span></span>, <span class="token-externalParam">times</span>: <span class="type-identifier-link"><span>Int</span></span> = 1) <span class="token-keyword">throws</span> -&gt; <span class="type-identifier-link"><span>String</span></span>"#;

    fn html_symbol<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("no symbol {id}"))
    }

    #[test]
    fn html_method_page_gives_labels_defaults_and_return() {
        let module = docc_page("lib", &[], "Framework", "Lib", "", "");
        let user = docc_page("lib/user", &["Lib"], "Structure", "User", "", "");
        let body = format!(
            r#"<div class="summary-section availability"><span class="platform">macOS 12.0+</span></div>{}<div class="primary-content"><div class="content"><p>Greets someone.</p></div></div>"#,
            html_decl(GREET_TOKENS)
        );
        let greet = docc_page(
            "lib/user/greet%28_%3Atimes%3A%29",
            &["Lib", "User"],
            "Instance Method",
            "greet(_:times:)",
            "",
            &body,
        );
        let s = adapt_html(&[&module, &user, &greet]).unwrap();
        let g = html_symbol(&s, "Lib.User.greet(_:times:)");
        assert_eq!(g.kind, Kind::Method);
        assert_eq!(g.visibility, Visibility::Public);
        let sig = g.signature.as_ref().expect("callable signature");
        assert_eq!(
            sig.params
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            ["other", "times"]
        );
        assert_eq!(
            sig.params[0].ty.as_ref().map(|t| t.text.as_str()),
            Some("String")
        );
        assert_eq!(sig.params[1].default.as_deref(), Some("1"));
        assert_eq!(
            sig.returns.as_ref().map(|t| t.text.as_str()),
            Some("String")
        );
        assert_eq!(sig.throws.len(), 1);
        assert_eq!(g.docs.as_deref(), Some("Greets someone."));
        assert_eq!(g.ext["html_key"], "Lib/User/greet(_:times:)");
        assert!(!g.ext.contains_key("usr"), "HTML has no USR");
        assert_eq!(s.source.tool, "docc-html");
        assert!(s.symbols.iter().any(|x| x.ext.contains_key("html_gaps")));
    }

    #[test]
    fn html_conformances_resolve_to_builtin_and_local_types() {
        let module = docc_page("lib", &[], "Framework", "Lib", "", "");
        let store = docc_page("lib/store", &["Lib"], "Protocol", "Store", "", "");
        let conforms = r#"<section class="contenttable"><div class="contenttable-section"><div class="section-title"><h3 class="contenttable-title">Conforms To</h3></div><div class="section-content"><ul><li class="relationships-item"><code>Swift<wbr>.Equatable</code></li><li class="relationships-item"><a href="/documentation/lib/store"><code>Store</code></a></li></ul></div></div></section>"#;
        let tag = docc_page("lib/tag", &["Lib"], "Structure", "Tag", "", conforms);
        let s = adapt_html(&[&module, &store, &tag]).unwrap();
        let t = html_symbol(&s, "Lib.Tag");
        let got: Vec<(&str, Option<&str>)> = t
            .supertypes
            .iter()
            .map(|x| (x.ty.text.as_str(), x.ty.target.as_deref()))
            .collect();
        assert_eq!(
            got,
            [("Store", Some("Lib.Store")), ("Swift.Equatable", None)]
        );
        assert_eq!(t.supertypes[0].ty.origin, Origin::Internal);
        assert_eq!(t.supertypes[1].ty.origin, Origin::Builtin);
    }

    #[test]
    fn html_case_title_drops_its_container_prefix() {
        let module = docc_page("lib", &[], "Framework", "Lib", "", "");
        let mode = docc_page("lib/mode", &["Lib"], "Enumeration", "Mode", "", "");
        let fast = docc_page(
            "lib/mode/fast",
            &["Lib", "Mode"],
            "Case",
            "Mode.fast",
            "",
            &html_decl(
                r#"<span class="token-keyword">case</span> <span class="token-identifier">fast</span>"#,
            ),
        );
        let s = adapt_html(&[&module, &mode, &fast]).unwrap();
        let c = html_symbol(&s, "Lib.Mode.fast");
        assert_eq!(c.kind, Kind::EnumCase);
        assert_eq!(c.parent.as_deref(), Some("Lib.Mode"));
    }

    #[test]
    fn html_deprecated_badge_marks_only_its_own_page() {
        let module = docc_page("lib", &[], "Framework", "Lib", "", "");
        let user = docc_page(
            "lib/user",
            &["Lib"],
            "Structure",
            "User",
            "",
            r#"<section class="contenttable"><div class="contenttable-section"><div class="section-title"><h3 class="contenttable-title">Type Methods</h3></div><div class="section-content"><a class="link" href="/documentation/lib/user/old%28%29"><code>old()</code></a><span class="badge badge-deprecated">Deprecated</span></div></div></section>"#,
        );
        let old = docc_page(
            "lib/user/old%28%29",
            &["Lib", "User"],
            "Type Method",
            "old()",
            r#"<span class="badge badge-deprecated">Deprecated</span>"#,
            &html_decl(
                r#"<span class="token-keyword">static</span> <span class="token-keyword">func</span> <span class="token-identifier">old</span>()"#,
            ),
        );
        let s = adapt_html(&[&module, &user, &old]).unwrap();
        assert!(html_symbol(&s, "Lib.User.old()").deprecated.is_some());
        assert!(html_symbol(&s, "Lib.User").deprecated.is_none());
    }

    #[test]
    fn html_required_member_is_a_protocol_requirement() {
        let module = docc_page("lib", &[], "Framework", "Lib", "", "");
        let store = docc_page("lib/store", &["Lib"], "Protocol", "Store", "", "");
        let save = docc_page(
            "lib/store/save%28_%3A%29",
            &["Lib", "Store"],
            "Instance Method",
            "save(_:)",
            "",
            &format!(
                r#"{}<div class="primary-content"><div class="description"><p class="requirement-metadata"><strong>Required</strong></p></div></div>"#,
                html_decl(
                    r#"<span class="token-keyword">func</span> <span class="token-identifier">save</span>(<span class="token-externalParam">_</span> <span class="token-internalParam">item</span>: <span class="type-identifier-link"><span>Item</span></span>)"#
                )
            ),
        );
        let s = adapt_html(&[&module, &store, &save]).unwrap();
        let m = html_symbol(&s, "Lib.Store.save(_:)");
        assert_eq!(m.parent.as_deref(), Some("Lib.Store"));
        assert_eq!(m.ext["protocol_requirement"], "required");
    }

    #[test]
    fn html_skips_collections_and_needs_a_symbol_page() {
        let module = docc_page("lib", &[], "Framework", "Lib", "", "");
        let collection = docc_page("lib/things", &["Lib"], "API Collection", "Things", "", "");
        let tag = docc_page("lib/tag", &["Lib"], "Structure", "Tag", "", "");
        let s = adapt_html(&[&module, &collection, &tag]).unwrap();
        assert_eq!(
            s.symbols.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
            ["Lib.Tag"]
        );
    }

    #[test]
    fn html_generic_parameters_and_where_clause_become_type_params() {
        let module = docc_page("lib", &[], "Framework", "Lib", "", "");
        let tokens = r#"<span class="token-keyword">func</span> <span class="token-identifier">h</span>&lt;<span class="token-genericParameter">T</span>&gt;(<span class="token-externalParam">_</span> <span class="token-internalParam">t</span>: <span class="type-identifier-link"><span>T</span></span>) -&gt; <span class="type-identifier-link"><span>T</span></span> where T : Hashable"#;
        let h = docc_page(
            "lib/h(_:)",
            &["Lib"],
            "Function",
            "h(_:)",
            "",
            &html_decl(tokens),
        );
        let s = adapt_html(&[&module, &h]).unwrap();
        let f = html_symbol(&s, "Lib.h(_:)");
        assert_eq!(f.type_params.len(), 1);
        assert_eq!(f.type_params[0].name, "T");
        let bounds: Vec<&str> = f.type_params[0]
            .bounds
            .iter()
            .map(|b| b.text.as_str())
            .collect();
        assert_eq!(bounds, ["Hashable"]);
    }

    #[test]
    fn html_module_without_public_api_is_empty_and_no_pages_is_an_error() {
        let module = docc_page("lib", &[], "Framework", "Lib", "", "");
        let s = adapt_html(&[&module]).unwrap();
        assert!(s.symbols.is_empty());
        assert_eq!(s.package, "Lib");
        assert!(adapt_html(&[]).is_err());
    }
}
