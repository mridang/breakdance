//! Reads the text of Go declarations: the identifier grammar, lists split at the top level,
//! parameter and type-parameter lists, signatures, and the qualification of bare type names.
//! Bracket matching is the core scanner, configured here for Go's brackets.

use super::model::{Context, NamedSpec, SignatureSpec};
use crate::base::html::Brackets;

/// Round brackets alone, with no string literals: the scan of a parameter or result list.
pub const PARENS: Brackets = Brackets {
    pairs: &[('(', ')')],
    quotes: &[],
    arrows: false,
};

/// Square brackets alone, with no string literals: the scan of type parameters and type arguments.
pub const SQUARE: Brackets = Brackets {
    pairs: &[('[', ']')],
    quotes: &[],
    arrows: false,
};

/// Curly braces alone, with no string literals: the scan of a struct or interface body.
pub const CURLY: Brackets = Brackets {
    pairs: &[('{', '}')],
    quotes: &[],
    arrows: false,
};

/// Round, square and curly brackets together, with no string literals: the top-level scan of type
/// text. Struct tags never reach it, because the field reader splits them off first.
const ALL: Brackets = Brackets {
    pairs: &[('(', ')'), ('[', ']'), ('{', '}')],
    quotes: &[],
    arrows: false,
};

/// The predeclared identifiers that a type reference may use without qualification.
pub const PREDECLARED: &[&str] = &[
    "bool",
    "byte",
    "comparable",
    "complex64",
    "complex128",
    "error",
    "float32",
    "float64",
    "int",
    "int8",
    "int16",
    "int32",
    "int64",
    "rune",
    "string",
    "uint",
    "uint8",
    "uint16",
    "uint32",
    "uint64",
    "uintptr",
    "any",
    "nil",
];

/// A slice of declaration text, read with the identifier and top-level scans below.
pub struct Code<'a>(pub &'a str);

impl<'a> Code<'a> {
    /// The byte offset of the first whitespace that sits outside every bracket.
    pub fn top_space(&self) -> Option<usize> {
        ALL.top_starts(self.0)
            .into_iter()
            .find(|&i| self.0[i..].starts_with(char::is_whitespace))
    }

    /// Reports whether the whole text is one identifier, which is not empty and not a number.
    pub fn is_ident(&self) -> bool {
        let s = self.0;
        !s.is_empty()
            && !s.starts_with(|c: char| c.is_ascii_digit())
            && s.chars().all(|c| c.is_alphanumeric() || c == '_')
    }

    /// The identifier the text starts with, empty when it starts with anything else.
    pub fn ident_prefix(&self) -> &'a str {
        let s = self.0;
        let end = s
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(s.len());
        &s[..end]
    }
}

/// Splits text on a separator that sits outside any brackets. Each piece is trimmed and empty
/// pieces are dropped, so a trailing separator adds nothing.
pub fn split_top(s: &str, sep: char) -> Vec<String> {
    ALL.split_top(s, sep)
        .into_iter()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

/// Returns the type parameter names declared on a receiver such as `T[K, V]`, or none without a
/// bracketed list.
pub fn recv_tparams(recv: &str) -> Option<Vec<String>> {
    let open = recv.find('[')?;
    let close = SQUARE.matching_close(recv, open)?;
    Some(
        split_top(&recv[open + 1..close], ',')
            .iter()
            .filter_map(|a| a.split_whitespace().next().map(String::from))
            .collect(),
    )
}

/// Removes a pointer marker and any type arguments from a receiver, leaving the bare type name.
pub fn strip_recv(recv: &str) -> String {
    let r = recv.trim_start_matches('*');
    match r.find('[') {
        Some(i) => r[..i].to_string(),
        None => r.to_string(),
    }
}

/// The line without its trailing line comment. A `//` inside a struct tag is not a comment.
pub fn strip_comment(line: &str) -> &str {
    match line.find("//") {
        Some(i) if !line[..i].contains('`') => line[..i].trim(),
        _ => line.trim(),
    }
}

/// The text between the braces of a block, as one logical line per member. A line that opens more
/// brackets than it closes runs on into the next until they balance, and comment-only lines are
/// dropped.
pub fn body_lines(text: &str) -> Vec<String> {
    let (_, cur, out) = text
        .lines()
        .map(strip_comment)
        .filter(|line| !line.is_empty())
        .fold(
            (0i32, String::new(), Vec::<String>::new()),
            |(depth, cur, out), line| {
                let cur = if cur.is_empty() {
                    line.to_string()
                } else {
                    format!("{cur} {line}")
                };
                let opens = line.matches(['{', '(']).count() as i32;
                let closes = line.matches(['}', ')']).count() as i32;
                let depth = depth + opens - closes;
                if depth <= 0 {
                    let out: Vec<String> = out.into_iter().chain([cur]).collect();
                    (0, String::new(), out)
                } else {
                    (depth, cur, out)
                }
            },
        );
    if cur.is_empty() {
        out
    } else {
        out.into_iter().chain([cur]).collect()
    }
}

/// A named entry with its type text.
fn named(name: String, ty: &str) -> NamedSpec {
    NamedSpec {
        name,
        ty: ty.to_string(),
    }
}

/// An unnamed entry with its type text.
fn unnamed(ty: String) -> NamedSpec {
    NamedSpec {
        name: String::new(),
        ty,
    }
}

/// The entries of a parameter or result list, and whether the last one is variadic. A variadic
/// `...T` is read as `[]T`. An entry that names several parameters shares the type that follows.
pub fn param_list(text: &str) -> (Vec<NamedSpec>, bool) {
    let items: Vec<(Option<String>, Option<String>)> = split_top(text, ',')
        .into_iter()
        .map(|piece| {
            let named_piece = Code(&piece).top_space().and_then(|i| {
                let (n, t) = (&piece[..i], piece[i..].trim());
                (Code(n).is_ident()
                    && !matches!(n, "func" | "map" | "chan" | "struct" | "interface"))
                .then(|| (n.to_string(), t.to_string()))
            });
            match named_piece {
                Some((n, t)) => (Some(n), Some(t)),
                None if Code(&piece).is_ident() => (Some(piece), None),
                None => (None, Some(piece)),
            }
        })
        .collect();
    let named_mode = items.iter().any(|(n, t)| n.is_some() && t.is_some());
    let (out, _) = items.into_iter().fold(
        (Vec::<NamedSpec>::new(), Vec::<String>::new()),
        |(out, pending), (n, t)| match (n, t) {
            (Some(n), Some(t)) => {
                let shared = pending.into_iter().map(|p| named(p, &t));
                let out: Vec<NamedSpec> = out
                    .into_iter()
                    .chain(shared)
                    .chain([named(n, &t)])
                    .collect();
                (out, Vec::new())
            }
            (Some(n), None) if named_mode => (out, pending.into_iter().chain([n]).collect()),
            (Some(n), None) => (out.into_iter().chain([unnamed(n)]).collect(), pending),
            (None, Some(t)) => (out.into_iter().chain([unnamed(t)]).collect(), pending),
            (None, None) => (out, pending),
        },
    );
    let variadic = out.last().is_some_and(|p| p.ty.starts_with("..."));
    let n = out.len();
    let out = out
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            if variadic && i + 1 == n {
                NamedSpec {
                    ty: format!("[]{}", &p.ty[3..]),
                    ..p
                }
            } else {
                p
            }
        })
        .collect();
    (out, variadic)
}

/// A function signature read from the text that starts at its parameter list, with the type
/// parameters it declares and the names in scope. None when the parameter list never closes.
pub fn signature_spec(
    text: &str,
    type_params: Vec<NamedSpec>,
    scope: &[String],
    cx: &Context<'_>,
) -> Option<SignatureSpec> {
    let s = text.trim();
    let close = PARENS.matching_close(s, 0)?;
    let (params, variadic) = param_list(&s[1..close]);
    let res = s[close + 1..].trim();
    let results = if res.is_empty() {
        vec![]
    } else if res.starts_with('(') {
        param_list(&res[1..PARENS.matching_close(res, 0)?]).0
    } else {
        vec![unnamed(res.to_string())]
    };
    Some(SignatureSpec {
        type_params,
        params: qualify_params(cx, params, scope),
        results: qualify_params(cx, results, scope),
        variadic,
    })
}

/// The type parameters of a list such as `K comparable, V any`, with their constraints qualified
/// against the names the list declares.
pub fn type_params(text: &str, cx: &Context<'_>) -> Vec<NamedSpec> {
    let (tps, _) = param_list(text);
    let scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
    qualify_params(cx, tps, &scope)
}

/// Qualifies the type of every entry in a list.
pub fn qualify_params(cx: &Context<'_>, ps: Vec<NamedSpec>, scope: &[String]) -> Vec<NamedSpec> {
    ps.into_iter()
        .map(|p| NamedSpec {
            ty: qualify(cx, &p.ty, scope),
            ..p
        })
        .collect()
}

/// Qualifies every bare name in a type text. A name the page links to takes the link's target, a
/// name in `scope` or a predeclared name stays as it is, and any other name belongs to the package.
pub fn qualify(cx: &Context<'_>, ty: &str, scope: &[String]) -> String {
    let chars: Vec<char> = ty.trim().chars().collect();
    qualify_chars(cx, &chars, scope)
}

/// Qualifies the characters of a type text, one name run at a time.
fn qualify_chars(cx: &Context<'_>, b: &[char], scope: &[String]) -> String {
    match b.first() {
        None => String::new(),
        Some(&c) if c.is_alphabetic() || c == '_' => {
            let end = b
                .iter()
                .position(|&c| !(c.is_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(b.len());
            let run: String = b[..end].iter().collect();
            let calls = b[end..].iter().find(|c| !c.is_whitespace()) == Some(&'(');
            let text = if calls && run != "func" {
                run
            } else {
                qualify_run(cx, &run, scope)
            };
            text + &qualify_chars(cx, &b[end..], scope)
        }
        Some(c) if c.is_ascii_digit() => {
            let end = b
                .iter()
                .position(|c| !c.is_alphanumeric())
                .unwrap_or(b.len());
            b[..end].iter().collect::<String>() + &qualify_chars(cx, &b[end..], scope)
        }
        Some(c) => c.to_string() + &qualify_chars(cx, &b[1..], scope),
    }
}

/// The qualified form of one name run: its link target, or the run itself when it is not a bare
/// name, or the package-qualified name.
fn qualify_run(cx: &Context<'_>, run: &str, scope: &[String]) -> String {
    if let Some(q) = cx.links.get(run) {
        q.clone()
    } else if run.contains('.')
        || matches!(run, "func" | "struct" | "interface" | "map" | "chan")
        || PREDECLARED.contains(&run)
        || scope.iter().any(|s| s == run)
    {
        run.to_string()
    } else {
        format!("{}.{run}", cx.own)
    }
}

/// The type a reference names, read past its pointer, channel, slice, map and variadic prefixes.
pub fn element_head(text: &str) -> Option<&str> {
    if let Some(r) = text.strip_prefix('*') {
        element_head(r)
    } else if let Some(r) = text.strip_prefix("<-chan ") {
        element_head(r)
    } else if let Some(r) = text.strip_prefix("chan<- ") {
        element_head(r)
    } else if let Some(r) = text.strip_prefix("chan ") {
        element_head(r)
    } else if let Some(r) = text.strip_prefix("...") {
        element_head(r)
    } else if let Some(r) = text.strip_prefix('~') {
        element_head(r)
    } else if text.starts_with("map[") {
        let i = SQUARE.matching_close(text, 3)?;
        element_head(&text[i + 1..])
    } else if text.starts_with('[') {
        let i = SQUARE.matching_close(text, 0)?;
        element_head(&text[i + 1..])
    } else {
        Some(text)
    }
}
