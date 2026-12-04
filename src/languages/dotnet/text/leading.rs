//! Reads leading attributes and the parameter list of a declaration.

use crate::languages::dotnet::raw::consts::{MODS, VIS};
use crate::languages::dotnet::text::brackets::close_index;

/// Modifiers and the access keyword at the front of a declaration, and the text after them.
pub(crate) fn leading(s: &str) -> (Option<String>, Vec<String>, &str) {
    let mut vis = None;
    let mut mods = vec![];
    let mut s = s.trim_start();
    loop {
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        let tok = &s[..end];
        if VIS.contains(&tok) {
            let after = s[end..].trim_start();
            let next_end = after.find(char::is_whitespace).unwrap_or(after.len());
            let next = &after[..next_end];
            if (tok, next) == ("protected", "internal") {
                vis = Some("protected internal".to_string());
                s = after[next_end..].trim_start();
            } else if (tok, next) == ("private", "protected") {
                vis = Some("private protected".to_string());
                s = after[next_end..].trim_start();
            } else {
                vis = Some(tok.to_string());
                s = after;
            }
        } else if MODS.contains(&tok) {
            mods.push(tok.to_string());
            s = s[end..].trim_start();
        } else {
            return (vis, mods, s);
        }
    }
}

/// Parameter list of a callable declaration, or the bracketed list of an indexer.
pub(crate) fn param_list(rest: &str) -> Option<&str> {
    if let Some(i) = rest.find("this[") {
        let open = i + 4;
        let end = close_index(&rest[open..], '[', ']')?;
        return Some(&rest[open + 1..open + end - 1]);
    }
    let mut angle = 0i32;
    let mut prev_nonspace: Option<char> = None;
    for (i, c) in rest.char_indices() {
        match c {
            '<' => angle += 1,
            '>' => angle -= 1,
            '(' if angle == 0 && prev_nonspace.is_some_and(|p| p != '(' && p != ',') => {
                let end = close_index(&rest[i..], '(', ')')?;
                return Some(&rest[i + 1..i + end - 1]);
            }
            _ => {}
        }
        if !c.is_whitespace() {
            prev_nonspace = Some(c);
        }
    }
    None
}
