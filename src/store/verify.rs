//! Losslessness audit: re-reads a revision's raw blob and checks that every JSON leaf (or HTML
//! text node) is represented somewhere in the stored rows or their `extra_json`.
//!
//! "Represented" means the value is found among the stored text values (exact, or as a substring
//! after whitespace is collapsed). `null` and `false` carry no content and always count as
//! represented. A number must appear as a whole token. A `true` flag counts when its key name
//! (without an `is`/`has` prefix) appears as a stored word, such as a modifier or annotation.

use super::Store;
use crate::adapters::InputFormat;
use anyhow::{Context, Result, bail};
use scraper::{Html, Node};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;

/// One JSON key path (arrays collapse to `[]`) or HTML element path with unrepresented values.
#[derive(Debug, Clone, PartialEq)]
pub struct Missing {
    pub path: String,
    pub total: usize,
    pub missing: usize,
    pub example: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub revision: i64,
    pub language: String,
    pub format: InputFormat,
    pub tool: String,
    pub sha256: String,
    pub created_at: String,
    /// Values examined: JSON leaves or HTML text nodes.
    pub examined: usize,
    pub missing: Vec<Missing>,
}

impl Report {
    pub fn missing_values(&self) -> usize {
        self.missing.iter().map(|m| m.missing).sum()
    }

    pub fn text(&self, examples: usize) -> String {
        let unit = match self.format {
            InputFormat::Json => "JSON leaves",
            InputFormat::Html => "HTML text nodes",
            InputFormat::Xml => "XML nodes",
        };
        let mut out = String::new();
        let _ = writeln!(
            out,
            "{} (revision {}): {} of {} {unit} unrepresented, in {} path(s)",
            self.language,
            self.revision,
            self.missing_values(),
            self.examined,
            self.missing.len()
        );
        let _ = writeln!(
            out,
            "  tool {}, sha256 {}, stored {}",
            self.tool, self.sha256, self.created_at
        );
        for m in self.missing.iter().take(examples) {
            let _ = writeln!(
                out,
                "  {}  {}/{}  e.g. {:?}",
                m.path, m.missing, m.total, m.example
            );
        }
        if self.missing.len() > examples {
            let _ = writeln!(out, "  ... {} more path(s)", self.missing.len() - examples);
        }
        out
    }
}

pub fn audit(store: &Store, revision: i64) -> Result<Report> {
    let rev = store.revision(revision)?;
    let index = Index::new(store.values(revision)?);
    let mut leaves: Vec<(String, Leaf)> = Vec::new();
    for input in &rev.inputs {
        let text = std::str::from_utf8(&input.bytes)
            .with_context(|| format!("{} is not UTF-8", input.name))?;
        match rev.format {
            InputFormat::Json => {
                let v: Value = serde_json::from_str(text)
                    .with_context(|| format!("{} is not JSON", input.name))?;
                walk_json(&v, String::new(), &mut leaves);
            }
            InputFormat::Html => walk_html(text, &mut leaves),
            InputFormat::Xml => {
                bail!("{} is XML; verify reads JSON and HTML only", input.name)
            }
        }
    }
    let mut by_path: BTreeMap<String, Missing> = BTreeMap::new();
    for (path, leaf) in &leaves {
        let entry = by_path.entry(path.clone()).or_insert_with(|| Missing {
            path: path.clone(),
            total: 0,
            missing: 0,
            example: String::new(),
        });
        entry.total += 1;
        if !index.has(leaf) {
            if entry.missing == 0 {
                entry.example = leaf.display();
            }
            entry.missing += 1;
        }
    }
    let mut missing: Vec<Missing> = by_path.into_values().filter(|m| m.missing > 0).collect();
    missing.sort_by(|a, b| b.missing.cmp(&a.missing).then(a.path.cmp(&b.path)));
    Ok(Report {
        revision,
        language: rev.language,
        format: rev.format,
        tool: rev.tool,
        sha256: rev.sha256,
        created_at: rev.created_at,
        examined: leaves.len(),
        missing,
    })
}

enum Leaf {
    Text(String),
    Number(String),
    True(String),
}

impl Leaf {
    fn display(&self) -> String {
        let s = match self {
            Leaf::Text(s) | Leaf::Number(s) => s.clone(),
            Leaf::True(k) => format!("{k}: true"),
        };
        s.chars().take(80).collect()
    }
}

fn walk_json(v: &Value, path: String, out: &mut Vec<(String, Leaf)>) {
    match v {
        Value::Null | Value::Bool(false) => {}
        Value::Bool(true) => {
            let key = path.rsplit('.').next().unwrap_or("").trim_end_matches("[]");
            out.push((path.clone(), Leaf::True(key.to_string())));
        }
        Value::Number(n) => out.push((path, Leaf::Number(n.to_string()))),
        Value::String(s) => out.push((path, Leaf::Text(collapse(s)))),
        Value::Array(items) => {
            for item in items {
                walk_json(item, format!("{path}[]"), out);
            }
        }
        Value::Object(map) => {
            for (k, item) in map {
                let child = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                walk_json(item, child, out);
            }
        }
    }
}

fn walk_html(text: &str, out: &mut Vec<(String, Leaf)>) {
    let doc = Html::parse_document(text);
    for node in doc.tree.nodes() {
        let Node::Text(t) = node.value() else {
            continue;
        };
        let s = collapse(t);
        if s.is_empty() {
            continue;
        }
        let mut chain: Vec<String> = Vec::new();
        let mut skip = false;
        for a in node.ancestors() {
            if let Node::Element(e) = a.value() {
                let name = e.name();
                skip |= matches!(name, "script" | "style" | "noscript");
                chain.push(name.to_string());
            }
        }
        if skip {
            continue;
        }
        chain.reverse();
        out.push((chain.join(">"), Leaf::Text(s)));
    }
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The stored values, indexed for the three lookups.
struct Index {
    exact: HashSet<String>,
    tokens: HashSet<String>,
    blob: String,
}

impl Index {
    fn new(values: Vec<String>) -> Self {
        let mut exact = HashSet::new();
        let mut tokens = HashSet::new();
        let mut blob = String::new();
        let mut add = |s: &str| {
            let c = collapse(s);
            for t in c.split(|ch: char| !ch.is_alphanumeric() && ch != '.' && ch != '-') {
                tokens.insert(t.to_lowercase());
            }
            blob.push_str(&c);
            blob.push('\u{0}');
            exact.insert(c);
        };
        for v in &values {
            add(v);
            // A symbol's `ext` is stored as JSON text: index its keys and leaves too.
            if let Ok(j) = serde_json::from_str::<Value>(v)
                && j.is_object()
            {
                {
                    let mut flat = Vec::new();
                    flatten(&j, &mut flat);
                    for f in &flat {
                        add(f);
                    }
                }
            }
        }
        Index {
            exact,
            tokens,
            blob,
        }
    }

    fn has(&self, leaf: &Leaf) -> bool {
        match leaf {
            Leaf::Text(s) => {
                s.is_empty() || self.exact.contains(s) || self.blob.contains(s.as_str())
            }
            Leaf::Number(n) => self.tokens.contains(n),
            Leaf::True(key) => {
                let k = key.to_lowercase();
                let k = k
                    .strip_prefix("is_")
                    .or_else(|| k.strip_prefix("has_"))
                    .or_else(|| k.strip_prefix("is").filter(|r| r.len() > 2))
                    .or_else(|| k.strip_prefix("has").filter(|r| r.len() > 2))
                    .unwrap_or(&k);
                self.tokens.contains(k)
            }
        }
    }
}

fn flatten(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Number(n) => out.push(n.to_string()),
        Value::Array(a) => a.iter().for_each(|x| flatten(x, out)),
        Value::Object(m) => {
            for (k, x) in m {
                out.push(k.clone());
                flatten(x, out);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters;
    use crate::store::RawInput;

    fn stored(language: &str, format: InputFormat, text: &str) -> (Store, i64) {
        let snap = adapters::adapt_with(language, format, &[text]).unwrap();
        let mut store = Store::in_memory().unwrap();
        let raw = RawInput {
            name: "in".into(),
            bytes: text.as_bytes().to_vec(),
        };
        let id = store.put(&snap, format, &[raw]).unwrap();
        (store, id)
    }

    #[test]
    fn json_paths_collapse_arrays_and_nest_objects() {
        let mut out = Vec::new();
        walk_json(
            &serde_json::json!({"a": [{"b": "x"}], "c": {"d": 1}, "e": true}),
            String::new(),
            &mut out,
        );
        let paths: Vec<_> = out.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(paths, ["a[].b", "c.d", "e"]);
    }

    #[test]
    fn a_value_found_nowhere_in_the_rows_is_reported_with_its_path() {
        let text = include_str!("../../languages/java/fixtures/samples/leakdemo.json");
        let (store, id) = stored("java", InputFormat::Json, text);
        let report = audit(&store, id).unwrap();
        assert!(report.examined > 0);
        let name = report
            .missing
            .iter()
            .find(|m| m.path == "types[].qualifiedName");
        assert!(name.is_none(), "qualified names are stored as ids");
        let mut doc: Value = serde_json::from_str(text).unwrap();
        doc["zzTop"] = Value::String("top-sentinel".into());
        doc["types"][0]["zzTampered"] = Value::String("unmapped-sentinel".into());
        let tampered = doc.to_string();
        let (store, id) = stored("java", InputFormat::Json, &tampered);
        let r = audit(&store, id).unwrap();
        let m = r
            .missing
            .iter()
            .find(|m| m.path.ends_with("zzTampered"))
            .unwrap();
        assert_eq!(m.example, "unmapped-sentinel");
        assert!(
            r.missing.iter().all(|m| m.path != "zzTop"),
            "scalar top-level keys are kept as snapshot extras"
        );
    }

    #[test]
    fn html_text_nodes_are_checked_by_element_path() {
        let mut out = Vec::new();
        walk_html(
            "<html><body><p>hello  <b>x</b></p><script>1</script></body></html>",
            &mut out,
        );
        let got: Vec<_> = out.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(got, ["html>body>p", "html>body>p>b"]);
    }

    #[test]
    fn flags_numbers_and_empty_values_follow_the_documented_rules() {
        let idx = Index::new(vec!["public static".into(), "line 42 here".into()]);
        assert!(idx.has(&Leaf::True("isStatic".into())));
        assert!(!idx.has(&Leaf::True("isSealed".into())));
        assert!(idx.has(&Leaf::Number("42".into())));
        assert!(!idx.has(&Leaf::Number("7".into())));
        assert!(idx.has(&Leaf::Text(String::new())));
    }
}
