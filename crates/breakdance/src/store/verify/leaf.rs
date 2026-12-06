use scraper::{Html, Node};

pub(super) enum Leaf {
    Text(String),
}

impl Leaf {
    pub(super) fn display(&self) -> String {
        let s = match self {
            Leaf::Text(s) => s.clone(),
        };
        s.chars().take(80).collect()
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
