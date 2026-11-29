use super::leaf::{Leaf, collapse};
use serde_json::Value;
use std::collections::HashSet;

/// The stored values, indexed for the three lookups.
pub(super) struct Index {
    exact: HashSet<String>,
    tokens: HashSet<String>,
    blob: String,
}

impl Index {
    pub(super) fn new(values: Vec<String>) -> Self {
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

    pub(super) fn has(&self, leaf: &Leaf) -> bool {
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

pub(super) fn flatten(v: &Value, out: &mut Vec<String>) {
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
