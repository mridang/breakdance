//! Rustdoc HTML conversion of Callable, callable, split_colon.

use super::*;

pub(crate) struct Callable {
    pub(crate) modifiers: Vec<String>,
    pub(crate) name: String,
    pub(crate) generics: Vec<Generic>,
    pub(crate) params: Vec<String>,
    pub(crate) ret: Option<String>,
}

/// A function declaration or a method heading, with `pub`, `fn` and the rest parsed out.
pub(crate) fn callable(decl: &str) -> Option<Callable> {
    let t = collapse_whitespace(decl);
    let (head, rest) = match t.strip_prefix("fn ") {
        Some(r) => ("", r),
        None => t.split_once(" fn ")?,
    };
    let mut modifiers = vec![];
    let mut words = head.split_whitespace();
    while let Some(w) = words.next() {
        match w {
            "const" | "async" | "unsafe" | "default" => modifiers.push(w.to_string()),
            "extern" => {
                let abi = words.next().unwrap_or("\"C\"");
                modifiers.push(format!("extern {abi}"));
            }
            _ => {}
        }
    }
    let name_len = rest
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    let name = rest[..name_len].to_string();
    let (generics, after) = leading_generics(&rest[name_len..]);
    let after = after.trim_start();
    if !after.starts_with('(') {
        return None;
    }
    let close = matching(after, 0)?;
    let params = split_top(&after[1..close], ',');
    let tail = after[close + 1..].trim_start();
    let ret = tail
        .strip_prefix("->")
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty());
    Some(Callable {
        modifiers,
        name,
        generics,
        params,
        ret,
    })
}

/// `pat: Type` in a parameter list, split at the first single colon.
pub(crate) fn split_colon(s: &str) -> Option<(String, String)> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    for i in 0..b.len() {
        match b[i] {
            b'(' | b'[' | b'<' => depth += 1,
            b')' | b']' => depth -= 1,
            b'>' if i == 0 || b[i - 1] != b'-' => depth -= 1,
            b':' if depth == 0 && b.get(i + 1) != Some(&b':') && (i == 0 || b[i - 1] != b':') => {
                return Some((s[..i].trim().to_string(), s[i + 1..].trim().to_string()));
            }
            _ => {}
        }
    }
    None
}
