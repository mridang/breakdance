use scraper::{Html, Node};
use serde_json::Value;

pub(super) enum Leaf {
    Text(String),
    Number(String),
    True(String),
}

impl Leaf {
    pub(super) fn display(&self) -> String {
        let s = match self {
            Leaf::Text(s) | Leaf::Number(s) => s.clone(),
            Leaf::True(k) => format!("{k}: true"),
        };
        s.chars().take(80).collect()
    }
}

pub(super) fn walk_json(v: &Value, path: String, out: &mut Vec<(String, Leaf)>) {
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

pub(super) fn walk_html(text: &str, out: &mut Vec<(String, Leaf)>) {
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

pub(super) fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
