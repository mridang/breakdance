//! Signature text as TypeDoc prints it: the parsed name, optionality, type parameters, parameters,
//! types and values, and the bracket scanning those readers need. Bracket matching never counts a
//! bracket inside a string literal, and `=>` is not a closing bracket.

use crate::base::html::collapse_whitespace;
use crate::model::{TypeParam, TypeRef};
use std::iter::{once, successors};

/// One signature's parsed text: optionality, type parameters, parameters, types and values.
#[derive(Default, Clone)]
pub(crate) struct SigText {
    pub(crate) optional: bool,
    pub(crate) tparams: Option<String>,
    /// `None` for a property, variable or alias; `Some` for anything callable.
    pub(crate) params: Option<Vec<ParamText>>,
    /// Property/variable/alias type, or the return type of a callable.
    pub(crate) ty: Option<String>,
    pub(crate) value: Option<String>,
    /// Inside `[...]` of an index signature.
    pub(crate) index_key: Option<String>,
}

impl SigText {
    /// The keywords a signature may start with, which name no part of the signature.
    const KEYWORDS: [&'static str; 3] = ["get ", "set ", "new "];

    /// Parses one signature as TypeDoc prints it: `name?<T>(a: X, b?: Y): Z`, `name: T = v`,
    /// `[key: K]: V`, `get name(): T`, `new Name<T>(...): Name<T>`.
    pub(crate) fn parse(text: &str) -> Self {
        let t = text.trim();
        if t.starts_with('[') {
            return index_signature(t);
        }
        let t = Self::KEYWORDS
            .iter()
            .find_map(|kw| t.strip_prefix(kw))
            .unwrap_or(t);
        let end = t.find(['<', '(', ':', '?', '=', ' ']).unwrap_or(t.len());
        let (optional, rest) = match t[end..].strip_prefix('?') {
            Some(r) => (true, r),
            None => (false, &t[end..]),
        };
        let (tparams, rest) = match rest.starts_with('<').then(|| closing(rest, 0)).flatten() {
            Some(c) => (Some(rest[..=c].to_string()), &rest[c + 1..]),
            None => (None, rest),
        };
        let (params, ty, value) = if rest.starts_with('(') {
            match closing(rest, 0) {
                Some(c) => (
                    Some(ParamText::parse_list(&rest[1..c])),
                    rest[c + 1..]
                        .trim_start()
                        .strip_prefix(':')
                        .map(collapse_whitespace),
                    None,
                ),
                None => (None, None, None),
            }
        } else if let Some(r) = rest.strip_prefix(':') {
            let r = r.trim_start();
            match find_top(r, " = ") {
                Some(i) => (
                    None,
                    Some(collapse_whitespace(&r[..i])),
                    Some(collapse_whitespace(&r[i + 3..])),
                ),
                None => (None, Some(collapse_whitespace(r)), None),
            }
        } else {
            (None, None, None)
        };
        SigText {
            optional,
            tparams,
            params,
            ty,
            value,
            index_key: None,
        }
    }
}

/// The signature of an index signature `[key: K]: V`: its key and value type, or nothing when the
/// key bracket never closes.
fn index_signature(t: &str) -> SigText {
    match closing(t, 0) {
        Some(c) => SigText {
            index_key: Some(t[1..c].trim().to_string()),
            ty: t[c + 1..]
                .trim_start()
                .strip_prefix(':')
                .map(collapse_whitespace),
            ..Default::default()
        },
        None => SigText::default(),
    }
}

/// One parameter as a signature's text prints it: `name?: T`, `...rest: T[]`.
#[derive(Clone)]
pub(crate) struct ParamText {
    pub(crate) name: String,
    pub(crate) rest: bool,
    pub(crate) optional: bool,
    pub(crate) ty: Option<String>,
}

impl ParamText {
    /// Parses the text between a signature's parentheses into its parameters.
    pub(crate) fn parse_list(text: &str) -> Vec<Self> {
        split_top(text, b',')
            .into_iter()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(Self::parse)
            .collect()
    }

    /// Parses one parameter: its rest marker, name, optional marker and type text.
    fn parse(text: &str) -> Self {
        let (rest, p) = match text.strip_prefix("...") {
            Some(r) => (true, r),
            None => (false, text),
        };
        let end = p.find([':', '?']).unwrap_or(p.len());
        let after = &p[end..];
        let (optional, after) = match after.strip_prefix('?') {
            Some(r) => (true, r),
            None => (false, after),
        };
        Self {
            name: p[..end].trim().to_string(),
            rest,
            optional,
            ty: after.strip_prefix(':').map(collapse_whitespace),
        }
    }
}

/// The type parameter list a signature prints: `<T extends X = Y, U>`. Text that is not a list
/// gives none.
pub(crate) fn type_params(text: &str) -> Vec<TypeParam> {
    let Some(inner) = text
        .trim()
        .strip_prefix('<')
        .and_then(|x| x.strip_suffix('>'))
    else {
        return vec![];
    };
    split_top(inner, b',')
        .into_iter()
        .filter_map(type_param)
        .collect()
}

/// One type parameter such as `in T extends X = Y`, with its bound and default.
fn type_param(item: &str) -> Option<TypeParam> {
    let item = item.trim();
    let item = item
        .strip_prefix("in ")
        .or_else(|| item.strip_prefix("out "))
        .or_else(|| item.strip_prefix("const "))
        .unwrap_or(item)
        .trim();
    let end = item
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(item.len());
    if end == 0 {
        return None;
    }
    let (bound, rest) = match item[end..].trim().strip_prefix("extends ") {
        Some(r) => {
            let cut = find_top(r, " = ").unwrap_or(r.len());
            (Some(collapse_whitespace(&r[..cut])), r[cut..].trim())
        }
        None => (None, item[end..].trim()),
    };
    Some(TypeParam {
        name: item[..end].to_string(),
        bounds: bound.map(|b| vec![TypeRef::text(b)]).unwrap_or_default(),
        variance: None,
        default: rest
            .strip_prefix('=')
            .map(|d| TypeRef::text(collapse_whitespace(d))),
    })
}

/// Where a bracket scan stands: the next byte to read, the bracket depth, the open quote, and the
/// byte the last step read outside quotes.
#[derive(Clone, Copy)]
struct Scan {
    at: usize,
    depth: i32,
    quote: Option<u8>,
    read: Option<Read>,
}

/// One byte read outside quotes: its position, whether it sat at the top level, and whether it
/// closed a bracket back to depth zero.
#[derive(Clone, Copy)]
struct Read {
    at: usize,
    top: bool,
    closes: bool,
}

/// The scan states from byte `from` on, each one step after the last, until the text ends.
fn scans(text: &[u8], from: usize) -> impl Iterator<Item = Scan> + '_ {
    successors(
        Some(Scan {
            at: from,
            depth: 0,
            quote: None,
            read: None,
        }),
        move |s| (s.at < text.len()).then(|| step(text, *s)),
    )
}

/// Reads the byte at the scan's position and returns the scan after it. An escape inside a quote
/// skips the byte it escapes.
fn step(text: &[u8], s: Scan) -> Scan {
    let c = text[s.at];
    match s.quote {
        Some(_) if c == b'\\' => Scan {
            at: s.at + 2,
            read: None,
            ..s
        },
        Some(q) if c == q => Scan {
            at: s.at + 1,
            quote: None,
            read: None,
            ..s
        },
        Some(_) => Scan {
            at: s.at + 1,
            read: None,
            ..s
        },
        None => {
            let (depth, quote) = match c {
                b'"' | b'\'' | b'`' => (s.depth, Some(c)),
                b'(' | b'[' | b'{' | b'<' => (s.depth + 1, None),
                b')' | b']' | b'}' => (s.depth - 1, None),
                b'>' if s.at == 0 || text[s.at - 1] != b'=' => (s.depth - 1, None),
                _ => (s.depth, None),
            };
            let closer = matches!(c, b')' | b']' | b'}')
                || (c == b'>' && (s.at == 0 || text[s.at - 1] != b'='));
            Scan {
                at: s.at + 1,
                depth,
                quote,
                read: Some(Read {
                    at: s.at,
                    top: s.depth == 0,
                    closes: closer && depth == 0,
                }),
            }
        }
    }
}

/// The pieces of `text` between its top-level occurrences of the byte `sep`.
pub(crate) fn split_top(text: &str, sep: u8) -> Vec<&str> {
    let bytes = text.as_bytes();
    let cuts: Vec<usize> = scans(bytes, 0)
        .filter_map(|s| s.read)
        .filter(|r| r.top && bytes[r.at] == sep)
        .map(|r| r.at)
        .collect();
    once(0)
        .chain(cuts.iter().map(|i| i + 1))
        .zip(cuts.iter().copied().chain(once(text.len())))
        .map(|(start, end)| &text[start..end])
        .collect()
}

/// The byte offset of the first top-level occurrence of `pat` in `text`.
pub(crate) fn find_top(text: &str, pat: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    scans(bytes, 0)
        .filter_map(|s| s.read)
        .find(|r| r.top && bytes[r.at..].starts_with(pat.as_bytes()))
        .map(|r| r.at)
}

/// The byte offset of the bracket that closes the one at `open`, when one does.
pub(crate) fn closing(text: &str, open: usize) -> Option<usize> {
    scans(text.as_bytes(), open)
        .filter_map(|s| s.read)
        .find(|r| r.closes)
        .map(|r| r.at)
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
