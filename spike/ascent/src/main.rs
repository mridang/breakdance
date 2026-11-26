//! Query-engine spike: API surface reachability and four queries, expressed as ascent rules.
//!
//! The loader (plain serde_json over `Value`) turns one snapshot into interned u32 facts.
//! Everything from `mentions`/`reach` onwards is ascent rules, evaluated by `run()`.

use anyhow::{Context, Result, bail};
use ascent::ascent;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Package,
    Class,
    Interface,
    Trait,
    Struct,
    Enum,
    EnumCase,
    Union,
    Protocol,
    Mixin,
    Extension,
    TypeAlias,
    Function,
    Method,
    Constructor,
    Property,
    Field,
    Constant,
    Variable,
    Event,
    Macro,
    Annotation,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Vis {
    Public,
    Protected,
    Internal,
    Private,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Origin {
    Internal,
    External,
    Builtin,
    Unknown,
    TypeParam,
}

fn is_public_vis(v: &Vis) -> bool {
    matches!(v, Vis::Public | Vis::Protected)
}

fn is_interface_kind(k: &Kind) -> bool {
    matches!(k, Kind::Interface | Kind::Protocol | Kind::Trait)
}

fn is_external(o: &Origin) -> bool {
    matches!(o, Origin::External)
}

fn is_unknown(o: &Origin) -> bool {
    matches!(o, Origin::Unknown)
}

ascent! {
    pub struct Surface;

    // Input facts (set by the loader before run()).
    relation symbol(u32);
    relation kind(u32, Kind);
    relation vis(u32, Vis);
    relation internal(u32);
    relation parent(u32, u32);
    relation mentions(u32, u32);
    relation supertype(u32, u32);
    relation arg(u32, u32);
    relation node_origin(u32, Origin, String);

    // Derived relations.
    relation has_parent(u32);
    relation own_public(u32);
    relation public(u32);
    relation iface(u32);
    relation reach(u32, u32);
    relation reaches(u32, u32);

    // Query outputs.
    relation exposed_interfaces(u32, u32);
    relation internal_leaks(u32, u32);
    relation external_leaks(u32, String);
    relation unknown_origin(u32, String);

    has_parent(c) <-- parent(c, _);
    own_public(s) <-- vis(s, v), if is_public_vis(v), !internal(s);
    public(s) <-- own_public(s), !has_parent(s);
    public(c) <-- own_public(c), parent(c, p), public(p);

    iface(s) <-- public(s), kind(s, k), if is_interface_kind(k);

    reach(a, b) <-- mentions(a, b);
    reach(a, b) <-- symbol(a), supertype(a, b);
    reach(a, b) <-- arg(a, b);
    reach(a, m) <-- symbol(a), parent(m, a), public(m);

    reaches(s, n) <-- public(s), reach(s, n);
    reaches(s, n) <-- reaches(s, m), reach(m, n);

    exposed_interfaces(i, u) <-- iface(i), public(u), mentions(u, i);
    internal_leaks(p, h) <-- public(p), reaches(p, h), symbol(h), !public(h);
    external_leaks(p, t) <-- public(p), reaches(p, n), node_origin(n, o, t), if is_external(o);
    unknown_origin(p, t) <-- public(p), reaches(p, n), node_origin(n, o, t), if is_unknown(o);
}

/// Everything the loader extracts from one snapshot, already interned.
#[derive(Default)]
struct Facts {
    names: Vec<String>,
    symbol: Vec<(u32,)>,
    kind: Vec<(u32, Kind)>,
    vis: Vec<(u32, Vis)>,
    internal: Vec<(u32,)>,
    parent: Vec<(u32, u32)>,
    mentions: Vec<(u32, u32)>,
    supertype: Vec<(u32, u32)>,
    arg: Vec<(u32, u32)>,
    node_origin: Vec<(u32, Origin, String)>,
    // Loader diagnostics.
    dangling_parents: usize,
    dangling_targets: usize,
    duplicate_ids: usize,
}

struct Loader {
    facts: Facts,
    sym_ids: HashMap<String, u32>,
    ext_ids: HashMap<String, u32>,
    declared: HashSet<u32>,
    /// Nodes whose origin and display text are already recorded (first occurrence wins).
    described: HashSet<u32>,
}

impl Loader {
    fn new() -> Self {
        Loader {
            facts: Facts::default(),
            sym_ids: HashMap::new(),
            ext_ids: HashMap::new(),
            declared: HashSet::new(),
            described: HashSet::new(),
        }
    }

    fn fresh(&mut self, name: String) -> u32 {
        self.facts.names.push(name);
        (self.facts.names.len() - 1) as u32
    }

    /// A symbol node: the id is the symbol id, so a `target` resolves to the declared symbol.
    fn sym_node(&mut self, id: &str) -> u32 {
        if let Some(n) = self.sym_ids.get(id) {
            return *n;
        }
        let n = self.fresh(id.to_string());
        self.sym_ids.insert(id.to_string(), n);
        n
    }

    /// A type node without a target, keyed by its exact text.
    fn ext_node(&mut self, text: &str) -> u32 {
        if let Some(n) = self.ext_ids.get(text) {
            return *n;
        }
        let n = self.fresh(format!("ext:{text}"));
        self.ext_ids.insert(text.to_string(), n);
        n
    }

    /// Turns a TypeRef into a node, records its origin and text on first sight, and links it to its
    /// generic arguments through `arg` (an argument is not a direct mention of the enclosing symbol).
    fn type_node(&mut self, t: &Value) -> Result<u32> {
        let text = t["text"].as_str().context("TypeRef without text")?.to_string();
        let origin = parse_origin(t["origin"].as_str().context("TypeRef without origin")?)?;
        let node = match t["target"].as_str() {
            Some(target) => self.sym_node(target),
            None => self.ext_node(&text),
        };
        if self.described.insert(node) {
            self.facts.node_origin.push((node, origin, text));
        }
        if let Some(args) = t["args"].as_array() {
            for a in args {
                let child = self.type_node(a)?;
                self.facts.arg.push((node, child));
            }
        }
        Ok(node)
    }

    fn add_symbol(&mut self, s: &Value) -> Result<()> {
        let id = s["id"].as_str().context("symbol without id")?;
        let n = self.sym_node(id);
        if !self.declared.insert(n) {
            self.facts.duplicate_ids += 1;
        }
        self.facts.symbol.push((n,));
        self.facts.kind.push((n, parse_kind(s["kind"].as_str().context("kind")?)?));
        self.facts.vis.push((n, parse_vis(s["visibility"].as_str().context("visibility")?)?));
        if s["internal"].as_bool().unwrap_or(false) {
            self.facts.internal.push((n,));
        }
        Ok(())
    }

    fn add_slots(&mut self, s: &Value) -> Result<()> {
        let me = self.sym_node(s["id"].as_str().context("id")?);
        if let Some(ty) = present(&s["ty"]) {
            let n = self.type_node(ty)?;
            self.facts.mentions.push((me, n));
        }
        if let Some(sig) = present(&s["signature"]) {
            for p in sig["params"].as_array().into_iter().flatten() {
                if let Some(ty) = present(&p["ty"]) {
                    let n = self.type_node(ty)?;
                    self.facts.mentions.push((me, n));
                }
            }
            if let Some(ty) = present(&sig["returns"]) {
                let n = self.type_node(ty)?;
                self.facts.mentions.push((me, n));
            }
            for ty in sig["throws"].as_array().into_iter().flatten() {
                let n = self.type_node(ty)?;
                self.facts.mentions.push((me, n));
            }
        }
        for tp in s["type_params"].as_array().into_iter().flatten() {
            for b in tp["bounds"].as_array().into_iter().flatten() {
                let n = self.type_node(b)?;
                self.facts.mentions.push((me, n));
            }
        }
        for st in s["supertypes"].as_array().into_iter().flatten() {
            let n = self.type_node(&st["ty"])?;
            self.facts.mentions.push((me, n));
            self.facts.supertype.push((me, n));
        }
        Ok(())
    }
}

/// `null` and missing keys both mean "absent".
fn present(v: &Value) -> Option<&Value> {
    if v.is_null() { None } else { Some(v) }
}

fn parse_origin(s: &str) -> Result<Origin> {
    Ok(match s {
        "internal" => Origin::Internal,
        "external" => Origin::External,
        "builtin" => Origin::Builtin,
        "unknown" => Origin::Unknown,
        "type_param" => Origin::TypeParam,
        other => bail!("unknown origin {other:?}"),
    })
}

fn parse_vis(s: &str) -> Result<Vis> {
    Ok(match s {
        "public" => Vis::Public,
        "protected" => Vis::Protected,
        "internal" => Vis::Internal,
        "private" => Vis::Private,
        "unknown" => Vis::Unknown,
        other => bail!("unknown visibility {other:?}"),
    })
}

fn parse_kind(s: &str) -> Result<Kind> {
    Ok(match s {
        "package" => Kind::Package,
        "class" => Kind::Class,
        "interface" => Kind::Interface,
        "trait" => Kind::Trait,
        "struct" => Kind::Struct,
        "enum" => Kind::Enum,
        "enum_case" => Kind::EnumCase,
        "union" => Kind::Union,
        "protocol" => Kind::Protocol,
        "mixin" => Kind::Mixin,
        "extension" => Kind::Extension,
        "type_alias" => Kind::TypeAlias,
        "function" => Kind::Function,
        "method" => Kind::Method,
        "constructor" => Kind::Constructor,
        "property" => Kind::Property,
        "field" => Kind::Field,
        "constant" => Kind::Constant,
        "variable" => Kind::Variable,
        "event" => Kind::Event,
        "macro" => Kind::Macro,
        "annotation" => Kind::Annotation,
        "other" => Kind::Other,
        other => bail!("unknown kind {other:?}"),
    })
}

/// Reads one snapshot file and interns it into ascent input facts.
fn load(path: &Path) -> Result<(Facts, String)> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let snap: Value = serde_json::from_str(&text).with_context(|| format!("parse {}", path.display()))?;
    let language = snap["language"].as_str().unwrap_or("?").to_string();
    let symbols = snap["symbols"].as_array().context("symbols array")?;

    let mut loader = Loader::new();
    for s in symbols {
        loader.add_symbol(s)?;
    }
    // Parents and slots are resolved after every symbol is declared, so forward references work.
    for s in symbols {
        let me = loader.sym_node(s["id"].as_str().context("id")?);
        if let Some(p) = present(&s["parent"]).and_then(Value::as_str) {
            let pn = loader.sym_node(p);
            if !loader.declared.contains(&pn) {
                loader.facts.dangling_parents += 1;
            }
            loader.facts.parent.push((me, pn));
        }
        loader.add_slots(s)?;
    }
    // Targets are counted after all slots are read, so a target declared later still counts as resolved.
    loader.facts.dangling_targets = loader
        .facts
        .mentions
        .iter()
        .map(|(_, n)| *n)
        .chain(loader.facts.node_origin.iter().map(|(n, _, _)| *n))
        .filter(|n| !loader.declared.contains(n) && !loader.facts.names[*n as usize].starts_with("ext:"))
        .collect::<HashSet<u32>>()
        .len();
    Ok((loader.facts, language))
}

struct Rows {
    symbols: usize,
    nodes: usize,
    dangling_parents: usize,
    dangling_targets: usize,
    duplicate_ids: usize,
    q1: Vec<(String, String)>,
    q2: Vec<(String, String)>,
    q3: Vec<(String, String)>,
    q4: Vec<(String, String)>,
}

/// Loads one snapshot and runs the four queries. Timing covers load + query + row extraction.
fn analyse(path: &Path) -> Result<(Rows, String)> {
    let (facts, language) = load(path)?;
    let symbols = facts.symbol.len();
    let nodes = facts.names.len();
    let (dangling_parents, dangling_targets, duplicate_ids) =
        (facts.dangling_parents, facts.dangling_targets, facts.duplicate_ids);
    let names = facts.names;

    let mut prog = Surface {
        symbol: facts.symbol,
        kind: facts.kind,
        vis: facts.vis,
        internal: facts.internal,
        parent: facts.parent,
        mentions: facts.mentions,
        supertype: facts.supertype,
        arg: facts.arg,
        node_origin: facts.node_origin,
        ..Default::default()
    };
    prog.run();

    let name = |n: &u32| names[*n as usize].clone();
    let sorted = |mut v: Vec<(String, String)>| {
        v.sort();
        v
    };
    let rows = Rows {
        symbols,
        nodes,
        dangling_parents,
        dangling_targets,
        duplicate_ids,
        q1: sorted(prog.exposed_interfaces.iter().map(|(i, u)| (name(i), name(u))).collect()),
        q2: sorted(prog.internal_leaks.iter().map(|(p, h)| (name(p), name(h))).collect()),
        q3: sorted(prog.external_leaks.iter().map(|(p, t)| (name(p), t.clone())).collect()),
        q4: sorted(prog.unknown_origin.iter().map(|(p, t)| (name(p), t.clone())).collect()),
    };
    Ok((rows, language))
}

fn print_rows(label: &str, rows: &[(String, String)]) {
    println!("  {label}: {} rows", rows.len());
    for (a, b) in rows.iter().take(5) {
        println!("      {a}  |  {b}");
    }
}

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn main() -> Result<()> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(data_dir())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();

    let out_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../out/ascent");
    std::fs::create_dir_all(&out_dir)?;
    for path in &files {
        let (rows, language) = analyse(path)?;
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        println!(
            "== {language} ({stem}): symbols={} nodes={} dangling_parents={} dangling_targets={} duplicate_ids={}",
            rows.symbols,
            rows.nodes,
            rows.dangling_parents,
            rows.dangling_targets,
            rows.duplicate_ids,
        );
        print_rows("Q1 exposed_interfaces", &rows.q1);
        print_rows("Q2 internal_leaks", &rows.q2);
        print_rows("Q3 external_leaks", &rows.q3);
        print_rows("Q4 unknown_origin", &rows.q4);
        for (i, q) in [&rows.q1, &rows.q2, &rows.q3, &rows.q4].into_iter().enumerate() {
            let text: String = q.iter().map(|(a, b)| format!("{a}\t{b}\n")).collect();
            std::fs::write(out_dir.join(format!("{stem}.q{}.tsv", i + 1)), text)?;
        }
    }

    // Timing: the largest snapshot by file size, five runs of load + query.
    let largest = files
        .iter()
        .max_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))
        .context("no snapshots")?;
    let mut times: Vec<Duration> = Vec::new();
    for _ in 0..5 {
        let t = Instant::now();
        let (_rows, _) = analyse(largest)?;
        times.push(t.elapsed());
    }
    times.sort();
    println!(
        "TIMING largest={} runs={} min={:?} median={:?} max={:?}",
        largest.file_name().unwrap_or_default().to_string_lossy(),
        times.len(),
        times[0],
        times[times.len() / 2],
        times[times.len() - 1],
    );
    Ok(())
}
