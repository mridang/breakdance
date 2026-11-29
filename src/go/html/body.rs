//! Splits a declaration body into one logical line per member, dropping line comments.

pub(crate) fn strip_comment(line: &str) -> &str {
    match line.find("//") {
        Some(i) if !line[..i].contains('`') => line[..i].trim(),
        _ => line.trim(),
    }
}

pub(crate) fn body_lines(body: &str) -> Vec<String> {
    let (mut depth, mut out, mut cur) = (0i32, vec![], String::new());
    for line in body.lines() {
        let l = strip_comment(line);
        if l.is_empty() {
            continue;
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(l);
        depth += l.matches(['{', '(']).count() as i32;
        depth -= l.matches(['}', ')']).count() as i32;
        if depth <= 0 {
            depth = 0;
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}
