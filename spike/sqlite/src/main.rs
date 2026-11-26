//! Query-engine spike, SQLite engine.
//!
//! Loads a `super_ast` snapshot into a normalised in-memory SQLite schema and runs the four
//! queries from SPEC.md. Schema, views and query SQL are plain text files in `queries/`, read at
//! runtime, so a query can be changed without recompiling this binary.
//!
//! Usage: `cargo run --release [-- --plan] [--data-dir <dir>]`. Runs every `*.json` snapshot in
//! `../data` (sorted) and writes the full row sets to `../out/sqlite/<lang>.q<n>.tsv`. `--plan` prints
//! EXPLAIN QUERY PLAN for each query; `--data-dir` reads snapshots from another directory.

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, params};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const QUERIES: [(&str, &str); 4] = [
    ("Q1 exposed_interfaces", "q1_exposed_interfaces.sql"),
    ("Q2 internal_leaks", "q2_internal_leaks.sql"),
    ("Q3 external_leaks", "q3_external_leaks.sql"),
    ("Q4 unknown_origin", "q4_unknown_origin.sql"),
];
/// Largest snapshot by bytes and by symbol count.
const LARGEST: &str = "dart";
const BENCH_RUNS: usize = 5;
const SAMPLE_ROWS: usize = 5;

type Row = (String, String);

#[derive(Default, Debug)]
struct Stats {
    symbols: usize,
    nodes: usize,
    mentions: usize,
    supertypes: usize,
    typeargs: usize,
    /// Node ids that resolve to a target id with no symbol row in the snapshot.
    targets_without_symbol: usize,
    /// Node ids seen with two different origins (first occurrence wins in the table).
    origin_conflicts: usize,
}

struct Loaded {
    conn: Connection,
    stats: Stats,
}

struct QueryResult {
    name: &'static str,
    rows: Vec<Row>,
}

fn main() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<String> = std::env::args().collect();
    let data_dir = match args.iter().position(|a| a == "--data-dir") {
        Some(i) => PathBuf::from(args.get(i + 1).context("--data-dir needs a path")?),
        None => root.join("..").join("data"),
    };
    let query_dir = root.join("queries");
    let show_plan = args.iter().any(|a| a == "--plan");
    let out_dir = root.join("..").join("out").join("sqlite");
    fs::create_dir_all(&out_dir)?;

    if show_plan {
        let loaded = load(&data_dir.join(format!("{LARGEST}.json")), &query_dir)?;
        for (name, file) in QUERIES {
            let sql = read_text(&query_dir.join(file))?;
            println!("== {name} plan ({LARGEST})");
            let mut st = loaded.conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
            let details = st.query_map([], |r| r.get::<_, String>(3))?;
            for d in details {
                println!("  {}", d?);
            }
        }
        println!();
    }

    for file in snapshot_files(&data_dir)? {
        let lang = file.trim_end_matches(".json").to_string();
        let started = Instant::now();
        let loaded = load(&data_dir.join(&file), &query_dir)?;
        let results = run_queries(&loaded.conn, &query_dir)?;
        let elapsed = started.elapsed();
        dump(&out_dir, &lang, &results)?;
        print_report(&lang, &loaded.stats, &results, elapsed);
    }

    // Repeat the largest snapshot to get a stable timing (load + all four queries).
    let path = data_dir.join(format!("{LARGEST}.json"));
    let mut times: Vec<Duration> = Vec::with_capacity(BENCH_RUNS);
    for _ in 0..BENCH_RUNS {
        let started = Instant::now();
        let loaded = load(&path, &query_dir)?;
        let _ = run_queries(&loaded.conn, &query_dir)?;
        times.push(started.elapsed());
    }
    times.sort();
    println!(
        "BENCH {LARGEST}: load+query wall time over {BENCH_RUNS} runs: min {} ms, median {} ms, max {} ms",
        ms(times[0]),
        ms(times[BENCH_RUNS / 2]),
        ms(times[BENCH_RUNS - 1]),
    );
    Ok(())
}

/// Every `*.json` snapshot in `dir`, sorted by file name.
fn snapshot_files(dir: &Path) -> Result<Vec<String>> {
    let mut files: Vec<String> = fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .filter(|n| n.ends_with(".json"))
        .collect();
    files.sort();
    Ok(files)
}

/// Writes the full sorted row set of each query to `<out_dir>/<lang>.q<n>.tsv`, one `a<TAB>b` per line.
fn dump(out_dir: &Path, lang: &str, results: &[QueryResult]) -> Result<()> {
    for (i, r) in results.iter().enumerate() {
        let mut text = String::new();
        for (a, b) in &r.rows {
            text.push_str(a);
            text.push('\t');
            text.push_str(b);
            text.push('\n');
        }
        fs::write(out_dir.join(format!("{lang}.q{}.tsv", i + 1)), text)?;
    }
    Ok(())
}

fn ms(d: Duration) -> String {
    format!("{:.2}", d.as_secs_f64() * 1000.0)
}

fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

fn str_field<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .with_context(|| format!("missing string field `{key}`"))
}

/// One TypeRef occurrence, flattened: the node it denotes plus everything it implies.
struct TypeWalk<'a> {
    nodes: &'a mut Vec<(String, String, String)>,
    args: &'a mut Vec<(String, String)>,
}

/// Returns the node id of a TypeRef and records its node row and its generic-argument edges.
fn type_node(t: &Value, walk: &mut TypeWalk) -> Result<String> {
    let text = str_field(t, "text")?;
    let origin = str_field(t, "origin")?;
    let id = match t.get("target").and_then(Value::as_str) {
        Some(target) => target.to_string(),
        None => format!("ext:{text}"),
    };
    walk.nodes.push((id.clone(), text.to_string(), origin.to_string()));
    if let Some(args) = t.get("args").and_then(Value::as_array) {
        for a in args {
            let arg_id = type_node(a, walk)?;
            walk.args.push((id.clone(), arg_id));
        }
    }
    Ok(id)
}

fn load(path: &Path, query_dir: &Path) -> Result<Loaded> {
    let snapshot: Value = serde_json::from_str(&read_text(path)?)
        .with_context(|| format!("parsing {}", path.display()))?;
    let symbols = snapshot
        .get("symbols")
        .and_then(Value::as_array)
        .context("snapshot has no symbols array")?;

    let mut conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    conn.execute_batch(&read_text(&query_dir.join("schema.sql"))?)?;
    conn.execute_batch(&read_text(&query_dir.join("views.sql"))?)?;

    let mut stats = Stats::default();
    let symbol_ids: HashSet<&str> = symbols
        .iter()
        .filter_map(|s| s.get("id").and_then(Value::as_str))
        .collect();

    // Flatten every fact first, so the inserts below are plain row writes.
    let mut nodes: Vec<(String, String, String)> = Vec::new();
    let mut args: Vec<(String, String)> = Vec::new();
    let mut mentions: Vec<(String, String)> = Vec::new();
    let mut supers: Vec<(String, String, String)> = Vec::new();

    for s in symbols {
        let from = str_field(s, "id")?.to_string();
        let mut walk = TypeWalk { nodes: &mut nodes, args: &mut args };
        let mut top: Vec<String> = Vec::new();

        if let Some(ty) = s.get("ty").filter(|v| !v.is_null()) {
            top.push(type_node(ty, &mut walk)?);
        }
        if let Some(sig) = s.get("signature").filter(|v| !v.is_null()) {
            for p in sig.get("params").and_then(Value::as_array).into_iter().flatten() {
                if let Some(ty) = p.get("ty").filter(|v| !v.is_null()) {
                    top.push(type_node(ty, &mut walk)?);
                }
            }
            if let Some(ret) = sig.get("returns").filter(|v| !v.is_null()) {
                top.push(type_node(ret, &mut walk)?);
            }
            for t in sig.get("throws").and_then(Value::as_array).into_iter().flatten() {
                top.push(type_node(t, &mut walk)?);
            }
        }
        for tp in s.get("type_params").and_then(Value::as_array).into_iter().flatten() {
            for b in tp.get("bounds").and_then(Value::as_array).into_iter().flatten() {
                top.push(type_node(b, &mut walk)?);
            }
        }
        for st in s.get("supertypes").and_then(Value::as_array).into_iter().flatten() {
            let relation = str_field(st, "relation")?.to_string();
            let ty = st.get("ty").context("supertype without ty")?;
            let to = type_node(ty, &mut walk)?;
            supers.push((from.clone(), to.clone(), relation));
            top.push(to);
        }
        for to in top {
            mentions.push((from.clone(), to));
        }
    }

    // Node rows: the same node id may come from several occurrences; the origin must agree.
    let mut origin_of: HashMap<&str, &str> = HashMap::new();
    let mut node_rows: Vec<&(String, String, String)> = Vec::new();
    for n in &nodes {
        match origin_of.get(n.0.as_str()) {
            Some(prev) if *prev != n.2.as_str() => stats.origin_conflicts += 1,
            Some(_) => {}
            None => {
                origin_of.insert(n.0.as_str(), n.2.as_str());
                node_rows.push(n);
            }
        }
    }
    let mut seen_target_missing: HashSet<&str> = HashSet::new();
    for (id, _, _) in &node_rows {
        if !id.starts_with("ext:") && !symbol_ids.contains(id.as_str()) {
            seen_target_missing.insert(id.as_str());
        }
    }
    stats.targets_without_symbol = seen_target_missing.len();
    stats.nodes = node_rows.len();
    stats.symbols = symbols.len();

    let tx = conn.transaction()?;
    // Symbols reference their parents, and nodes are referenced by rows written before them in
    // this loop, so defer the foreign key checks to commit time.
    tx.execute_batch("PRAGMA defer_foreign_keys = ON;")?;
    {
        let mut ins = tx.prepare(
            "INSERT INTO symbol (id, kind, name, visibility, internal, parent_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for s in symbols {
            let internal = s.get("internal").and_then(Value::as_bool).unwrap_or(false);
            let parent = s.get("parent").and_then(Value::as_str);
            ins.execute(params![
                str_field(s, "id")?,
                str_field(s, "kind")?,
                str_field(s, "name")?,
                str_field(s, "visibility")?,
                internal as i64,
                parent,
            ])?;
        }
    }
    {
        let mut ins = tx.prepare("INSERT OR IGNORE INTO node (id, text, origin) VALUES (?1, ?2, ?3)")?;
        for (id, text, origin) in node_rows {
            ins.execute(params![id, text, origin])?;
        }
    }
    {
        let mut ins = tx.prepare("INSERT OR IGNORE INTO typearg (outer_id, arg_id) VALUES (?1, ?2)")?;
        for (outer, arg) in &args {
            ins.execute(params![outer, arg])?;
        }
        stats.typeargs = args.len();
    }
    {
        let mut ins = tx.prepare("INSERT OR IGNORE INTO mention (from_id, to_id) VALUES (?1, ?2)")?;
        for (from, to) in &mentions {
            ins.execute(params![from, to])?;
        }
        stats.mentions = mentions.len();
    }
    {
        let mut ins = tx.prepare(
            "INSERT OR IGNORE INTO supertype (from_id, to_id, relation) VALUES (?1, ?2, ?3)",
        )?;
        for (from, to, rel) in &supers {
            ins.execute(params![from, to, rel])?;
        }
        stats.supertypes = supers.len();
    }
    tx.execute_batch(&read_text(&query_dir.join("derive.sql"))?)?;
    tx.commit()?;
    Ok(Loaded { conn, stats })
}

fn run_queries(conn: &Connection, query_dir: &Path) -> Result<Vec<QueryResult>> {
    let mut out = Vec::with_capacity(QUERIES.len());
    for (name, file) in QUERIES {
        let sql = read_text(&query_dir.join(file))?;
        let mut st = conn.prepare(&sql).with_context(|| format!("preparing {name}"))?;
        let mapped = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut rows = mapped.collect::<rusqlite::Result<Vec<Row>>>()?;
        rows.sort();
        out.push(QueryResult { name, rows });
    }
    if out.len() != QUERIES.len() {
        bail!("query count mismatch");
    }
    Ok(out)
}

fn print_report(lang: &str, stats: &Stats, results: &[QueryResult], elapsed: Duration) {
    println!(
        "== {lang}: {} symbols, {} type nodes, {} mentions, {} supertypes, {} type args",
        stats.symbols, stats.nodes, stats.mentions, stats.supertypes, stats.typeargs
    );
    println!(
        "   targets without symbol row: {}, origin conflicts: {}",
        stats.targets_without_symbol, stats.origin_conflicts
    );
    for r in results {
        println!("   {}: {} rows", r.name, r.rows.len());
        for (a, b) in r.rows.iter().take(SAMPLE_ROWS) {
            println!("      ({a}, {b})");
        }
    }
    println!("   load+query: {} ms", ms(elapsed));
    println!();
}
