//! One written Swift type in a single spelling, so two spellings of the same type compare equal:
//! `Dictionary<K, V>` and `[K: V]`, `Optional<T>` and `T?`, `Array<T>` and `[T]`, and a
//! non-generic typealias and the type it names. DocC writes the type as the author did, so the
//! text is all the reader has; a form this does not know stays as written and counts as a change.

use std::collections::BTreeMap;

/// The non-generic typealiases of one snapshot: the alias name and the type it names.
pub(crate) type Aliases = BTreeMap<String, String>;

/// The type text with every known alias replaced by the type it names, and every standard-library
/// generic spelled in its short form.
pub(crate) fn canonical(text: &str, aliases: &Aliases) -> String {
    let mut text = squeeze(text);
    for _ in 0..8 {
        let next = squeeze(&shorten(&expand(&text, aliases)));
        if next == text {
            break;
        }
        text = next;
    }
    text
}

/// The text with whitespace dropped, except one space between two word characters, and the
/// `Swift.` module prefix removed.
fn squeeze(text: &str) -> String {
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '@';
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (at, &c) in chars.iter().enumerate() {
        if c.is_whitespace() {
            let before = out.chars().last().is_some_and(word);
            let after = chars[at..]
                .iter()
                .find(|c| !c.is_whitespace())
                .is_some_and(|c| word(*c));
            if before && after && !out.ends_with(' ') {
                out.push(' ');
            }
        } else {
            out.push(c);
        }
    }
    strip_module(&out)
}

/// The text without a `Swift.` qualifier on a name.
fn strip_module(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("Swift.") {
        let before = rest[..at].chars().last();
        let attached = before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
        out.push_str(&rest[..at]);
        if attached {
            out.push_str("Swift.");
        }
        rest = &rest[at + "Swift.".len()..];
    }
    out.push_str(rest);
    out
}

/// Each whole word that names an alias, replaced by the type it names.
fn expand(text: &str, aliases: &Aliases) -> String {
    if aliases.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String, next: Option<char>| {
        let qualified = out.ends_with('.');
        match aliases.get(word.as_str()) {
            Some(target) if !qualified && next != Some('<') => {
                let plain = target
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '_' || c == '.');
                if plain || matches!(next, None | Some(',' | ')' | '>' | ']' | ':' | '?')) {
                    out.push_str(target);
                } else {
                    out.push('(');
                    out.push_str(target);
                    out.push(')');
                }
            }
            _ => out.push_str(word),
        }
        word.clear();
    };
    let chars: Vec<char> = text.chars().collect();
    for (at, &c) in chars.iter().enumerate() {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            if !word.is_empty() {
                flush(&mut word, &mut out, Some(c));
            }
            out.push(c);
        }
        if at + 1 == chars.len() && !word.is_empty() {
            flush(&mut word, &mut out, None);
        }
    }
    out
}

/// `Optional<T>`, `Array<T>` and `Dictionary<K, V>` written as `T?`, `[T]` and `[K:V]`.
fn shorten(text: &str) -> String {
    for (name, arity) in [("Optional<", 1), ("Array<", 1), ("Dictionary<", 2)] {
        let mut from = 0;
        while let Some(found) = text[from..].find(name) {
            let at = from + found;
            let attached = text[..at]
                .chars()
                .last()
                .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
            if attached {
                from = at + name.len();
                continue;
            }
            let open = at + name.len();
            let Some(close) = matching(text, open) else {
                return text.to_string();
            };
            let args = split_top(&text[open..close]);
            if args.len() != arity {
                from = open;
                continue;
            }
            let args: Vec<String> = args.iter().map(|a| shorten(a)).collect();
            let rewritten = match name {
                "Optional<" => format!("{}?", wrapped(&args[0])),
                "Array<" => format!("[{}]", args[0]),
                _ => format!("[{}:{}]", args[0], args[1]),
            };
            return format!("{}{rewritten}{}", &text[..at], shorten(&text[close + 1..]));
        }
    }
    text.to_string()
}

/// The type with parentheses around it when a `?` after it would bind to only its last part.
fn wrapped(ty: &str) -> String {
    let simple = ty
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
        || ty.ends_with(['?', ']', ')']) && !ty.contains("->") && !ty.contains(' ');
    if simple {
        ty.to_string()
    } else {
        format!("({ty})")
    }
}

/// The index of the `>` that closes the `<` before `open`.
fn matching(text: &str, open: usize) -> Option<usize> {
    let mut depth = 1;
    for (i, c) in text[open..].char_indices() {
        match c {
            '<' => depth += 1,
            '>' if !text[..open + i].ends_with('-') => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The text split at its top-level commas.
fn split_top(text: &str) -> Vec<String> {
    let commas: Vec<usize> = text
        .char_indices()
        .scan(0, |depth, (at, c)| {
            match c {
                '<' | '(' | '[' => *depth += 1,
                '>' | ')' | ']' => *depth -= 1,
                _ => {}
            }
            Some((at, c, *depth))
        })
        .filter(|&(_, c, depth)| c == ',' && depth == 0)
        .map(|(at, _, _)| at)
        .collect();
    let starts = std::iter::once(0).chain(commas.iter().map(|at| at + 1));
    let ends = commas.iter().copied().chain(std::iter::once(text.len()));
    starts
        .zip(ends)
        .map(|(start, end)| text[start..end].to_string())
        .collect()
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "spelling.test.rs"]
mod tests;
