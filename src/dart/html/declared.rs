//! What a member's declaration source says that its summary row does not: a getter, a setter's
//! parameter and a pair's setter.

use super::super::json::Obj;
use serde_json::json;

/// Whether a member's declaration has `kw name` as two words (`get name`, `set name(`).
pub(super) fn declares(decl: &str, kw: &str, name: &str) -> bool {
    let words: Vec<&str> = decl
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .filter(|w| !w.is_empty())
        .collect();
    words.windows(2).any(|w| w[0] == kw && w[1] == name)
}

/// The parameter name in a setter declaration (`set name(Type value);`).
pub(super) fn setter_param(decl: &str, name: &str) -> Option<String> {
    let flat = decl.split_whitespace().collect::<Vec<_>>().join(" ");
    let head = format!("set {name}(");
    let at = flat.find(&head)? + head.len();
    let mut depth = 1usize;
    let mut end = None;
    for (i, c) in flat[at..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(at + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let inner = &flat[at..end?];
    let last: String = inner
        .chars()
        .rev()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    (!last.is_empty()).then_some(last)
}

/// The setter that a getter-and-setter pair declares: the getter's type, one parameter.
pub(super) fn pair_setter(g: &Obj) -> Obj {
    let mut o = Obj::new();
    o.insert("name".into(), g.get("name").cloned().unwrap_or(json!("")));
    let mut p = json!({"name": "value", "kind": "requiredPositional"});
    if let Some(t) = g.get("returnType") {
        p["type"] = t.clone();
    }
    o.insert("parameters".into(), json!([p]));
    for key in ["static", "declaredIn"] {
        if let Some(v) = g.get(key) {
            o.insert(key.into(), v.clone());
        }
    }
    o
}
