//! Query-engine spike: loads API snapshots into an in-memory CozoDB and runs the four
//! queries from spike/SPEC.md. Query text lives in queries.cozo and is read at runtime.

use cozo::{DataValue, DbInstance, NamedRows, ScriptMutability};
use serde_json::Value as J;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

const BASE: &str = env!("CARGO_MANIFEST_DIR");

#[derive(Default)]
struct Facts {
    sym: BTreeSet<(String, String, String, bool)>,
    par: BTreeSet<(String, String)>,
    mentions: BTreeSet<(String, String)>,
    supt: BTreeSet<(String, String)>,
    tuse: BTreeSet<(String, String)>,
    tn: BTreeSet<(String, String, String)>,
}

impl Facts {
    /// Records a TypeRef as a node (its target, or `ext:<text>`) and its args, returning the node id.
    fn type_node(&mut self, t: &J) -> String {
        let text = t["text"].as_str().unwrap_or("").to_string();
        let origin = t["origin"].as_str().unwrap_or("unknown").to_string();
        let node = match t["target"].as_str() {
            Some(target) => target.to_string(),
            None => format!("ext:{text}"),
        };
        self.tn.insert((node.clone(), origin, text));
        for arg in t["args"].as_array().into_iter().flatten() {
            let a = self.type_node(arg);
            self.tuse.insert((node.clone(), a));
        }
        node
    }

    fn add_snapshot(&mut self, snap: &J) {
        for s in snap["symbols"].as_array().into_iter().flatten() {
            let id = s["id"].as_str().unwrap_or("").to_string();
            let kind = s["kind"].as_str().unwrap_or("").to_string();
            let vis = s["visibility"].as_str().unwrap_or("unknown").to_string();
            let internal = s["internal"].as_bool().unwrap_or(false);
            self.sym.insert((id.clone(), kind, vis, internal));
            if let Some(p) = s["parent"].as_str() {
                self.par.insert((id.clone(), p.to_string()));
            }
            let mut types: Vec<&J> = Vec::new();
            if !s["ty"].is_null() {
                types.push(&s["ty"]);
            }
            for tp in s["type_params"].as_array().into_iter().flatten() {
                types.extend(tp["bounds"].as_array().into_iter().flatten());
            }
            for sup in s["supertypes"].as_array().into_iter().flatten() {
                let n = self.type_node(&sup["ty"]);
                self.supt.insert((id.clone(), n.clone()));
                self.mentions.insert((id.clone(), n));
            }
            if s["signature"].is_object() {
                for p in s["signature"]["params"].as_array().into_iter().flatten() {
                    if !p["ty"].is_null() {
                        types.push(&p["ty"]);
                    }
                }
                if !s["signature"]["returns"].is_null() {
                    types.push(&s["signature"]["returns"]);
                }
                types.extend(s["signature"]["throws"].as_array().into_iter().flatten());
            }
            for t in types {
                let n = self.type_node(t);
                self.mentions.insert((id.clone(), n));
            }
        }
    }
}

fn rows_param(rows: impl Iterator<Item = J>) -> DataValue {
    DataValue::from(J::Array(rows.collect()))
}

fn load(db: &DbInstance, f: &Facts) -> Result<(), String> {
    let run = |script: &str, params: BTreeMap<String, DataValue>| -> Result<NamedRows, String> {
        db.run_script(script, params, ScriptMutability::Mutable)
            .map_err(|e| format!("{e:?}"))
    };
    for ddl in [
        ":create sym {id: String => kind: String, vis: String, internal: Bool}",
        ":create par {child: String => parent: String}",
        ":create mentions {sym: String, node: String}",
        ":create supt {sym: String, node: String}",
        ":create tuse {outer: String, arg: String}",
        ":create tn {node: String, origin: String, text: String}",
    ] {
        run(ddl, BTreeMap::new())?;
    }
    let mut p = BTreeMap::new();
    p.insert("sym".into(), rows_param(f.sym.iter().map(|(a, b, c, d)| J::Array(vec![J::from(a.as_str()), J::from(b.as_str()), J::from(c.as_str()), J::from(*d)]))));
    run("?[id, kind, vis, internal] <- $sym :put sym {id => kind, vis, internal}", p)?;
    let mut p = BTreeMap::new();
    p.insert("par".into(), rows_param(f.par.iter().map(|(a, b)| J::Array(vec![J::from(a.as_str()), J::from(b.as_str())]))));
    run("?[child, parent] <- $par :put par {child => parent}", p)?;
    let mut p = BTreeMap::new();
    p.insert("m".into(), rows_param(f.mentions.iter().map(|(a, b)| J::Array(vec![J::from(a.as_str()), J::from(b.as_str())]))));
    run("?[sym, node] <- $m :put mentions {sym, node}", p)?;
    let mut p = BTreeMap::new();
    p.insert("s".into(), rows_param(f.supt.iter().map(|(a, b)| J::Array(vec![J::from(a.as_str()), J::from(b.as_str())]))));
    run("?[sym, node] <- $s :put supt {sym, node}", p)?;
    let mut p = BTreeMap::new();
    p.insert("u".into(), rows_param(f.tuse.iter().map(|(a, b)| J::Array(vec![J::from(a.as_str()), J::from(b.as_str())]))));
    run("?[outer, arg] <- $u :put tuse {outer, arg}", p)?;
    let mut p = BTreeMap::new();
    p.insert("t".into(), rows_param(f.tn.iter().map(|(a, b, c)| J::Array(vec![J::from(a.as_str()), J::from(b.as_str()), J::from(c.as_str())]))));
    run("?[node, origin, text] <- $t :put tn {node, origin, text}", p)?;
    Ok(())
}

/// Splits queries.cozo into named sections; `---` separates statements inside a section.
fn sections(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut cur_name = String::new();
    let mut cur_stmt = String::new();
    let flush = |name: &str, stmt: &mut String, out: &mut BTreeMap<String, Vec<String>>| {
        if !stmt.trim().is_empty() {
            out.entry(name.to_string()).or_default().push(std::mem::take(stmt));
        }
        stmt.clear();
    };
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("%% ") {
            flush(&cur_name, &mut cur_stmt, &mut out);
            cur_name = name.trim().to_string();
        } else if line.trim() == "---" {
            flush(&cur_name, &mut cur_stmt, &mut out);
        } else {
            cur_stmt.push_str(line);
            cur_stmt.push('\n');
        }
    }
    flush(&cur_name, &mut cur_stmt, &mut out);
    out
}

fn str_of(v: &DataValue) -> String {
    match v {
        DataValue::Str(s) => s.to_string(),
        other => format!("{other:?}"),
    }
}

fn pairs(rows: &NamedRows) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = rows.rows.iter().map(|r| (str_of(&r[0]), str_of(&r[1]))).collect();
    v.sort();
    v
}

type Results = Vec<(&'static str, Vec<(String, String)>)>;

/// Loads one snapshot into a fresh in-memory database, runs the prelude, then every query section.
/// Returns the symbol count and the sorted row set of each query.
fn run_snapshot(
    path: &PathBuf,
    secs: &BTreeMap<String, Vec<String>>,
    prelude: &[String],
    names: &[&'static str],
) -> Result<(usize, Results), String> {
    let lang = path.file_stem().unwrap().to_string_lossy().to_string();
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let snap: J = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut facts = Facts::default();
    facts.add_snapshot(&snap);
    let db = DbInstance::new("mem", "", Default::default()).map_err(|e| format!("{e:?}"))?;
    load(&db, &facts)?;
    for stmt in prelude {
        db.run_script(stmt, BTreeMap::new(), ScriptMutability::Mutable)
            .map_err(|e| format!("{lang} prelude: {e:?}"))?;
    }
    let mut results = Vec::new();
    for n in names {
        for stmt in secs.get(*n).ok_or(format!("no section {n}"))? {
            let rows = db
                .run_script(stmt, BTreeMap::new(), ScriptMutability::Immutable)
                .map_err(|e| format!("{lang} {n}: {e:?}"))?;
            results.push((*n, pairs(&rows)));
        }
    }
    Ok((facts.sym.len(), results))
}

fn main() -> Result<(), String> {
    let data_dir: PathBuf = [BASE, "..", "data"].iter().collect();
    let queries = fs::read_to_string(PathBuf::from(BASE).join("queries.cozo")).map_err(|e| e.to_string())?;
    let secs = sections(&queries);
    let prelude = secs.get("prelude").ok_or("no prelude section")?;
    let names = ["q1", "q2", "q3", "q4"];

    let mut files: Vec<PathBuf> = fs::read_dir(&data_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x == "json").unwrap_or(false))
        .collect();
    files.sort();
    let out_dir: PathBuf = [BASE, "..", "out", "cozo"].iter().collect();
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    for path in files {
        let lang = path.file_stem().unwrap().to_string_lossy().to_string();
        let t0 = Instant::now();
        let (symbols, results) = run_snapshot(&path, &secs, prelude, &names)?;
        let elapsed = t0.elapsed();
        println!("== {lang}  symbols={symbols} elapsed={:.1}ms", elapsed.as_secs_f64() * 1000.0);
        for (n, rows) in &results {
            println!("  {n}: {} rows", rows.len());
            for (a, b) in rows.iter().take(5) {
                println!("      {a}  |  {b}");
            }
            let text: String = rows.iter().map(|(a, b)| format!("{a}\t{b}\n")).collect();
            fs::write(out_dir.join(format!("{lang}.{n}.tsv")), text).map_err(|e| e.to_string())?;
        }
    }

    // Timing: the largest snapshot (dart.json), five runs of load + prelude + all four queries.
    let big = data_dir.join("dart.json");
    let mut times = Vec::new();
    for _ in 0..5 {
        let t = Instant::now();
        run_snapshot(&big, &secs, prelude, &names)?;
        times.push(t.elapsed());
    }
    times.sort();
    println!("BENCH dart: load+query over 5 runs: min {:?} median {:?} max {:?}", times[0], times[2], times[4]);
    Ok(())
}
