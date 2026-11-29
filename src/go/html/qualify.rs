//! Qualifies bare type names with the package that declares them.

use super::links::Links;
use crate::go::predeclared::PREDECLARED;

pub(crate) fn qualify_run(run: &str, own: &str, links: &Links, scope: &[String]) -> String {
    if let Some(q) = links.get(run) {
        q.clone()
    } else if run.contains('.')
        || matches!(run, "func" | "struct" | "interface" | "map" | "chan")
        || PREDECLARED.contains(&run)
        || scope.iter().any(|s| s == run)
    {
        run.to_string()
    } else {
        format!("{own}.{run}")
    }
}

pub(crate) fn qualify(ty: &str, own: &str, links: &Links, scope: &[String]) -> String {
    let b: Vec<char> = ty.trim().chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < b.len() {
        let c = b[i];
        let start = i;
        if c.is_alphabetic() || c == '_' {
            while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_' || b[i] == '.') {
                i += 1;
            }
            let run: String = b[start..i].iter().collect();

            let calls = b[i..].iter().find(|c| !c.is_whitespace()) == Some(&'(');
            if calls && !matches!(run.as_str(), "func") {
                out.push_str(&run);
            } else {
                out.push_str(&qualify_run(&run, own, links, scope));
            }
        } else if c.is_ascii_digit() {
            while i < b.len() && b[i].is_alphanumeric() {
                out.push(b[i]);
                i += 1;
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}
