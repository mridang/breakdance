//! The text readers for declarations: the spelled text of a symbol, its brackets, its introducer,
//! its generic parameters, the type names it uses, its callable parameters and tail, and its
//! property or case type. Everything here works on the token list and the text it spells.

use super::model::{Frag, GConstraint, GParam, Generics, Sym};
use crate::model::{Origin, Param, ParamKind, TypeRef};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::{once, repeat_n};
use std::ops::ControlFlow::{self, Break, Continue};

/// Value in a [`lookup`] map that marks a generic parameter in scope rather than a USR.
pub(crate) const TYPE_PARAM: &str = "<type-param>";

/// The bracket depth and the character before the current one, while a declaration is scanned.
type Scan = (i32, Option<char>);

/// The spelling of every token, joined into the declaration text.
pub(crate) fn frag_text(decl: &[Frag]) -> String {
    decl.iter().map(|f| f.spelling.as_str()).collect()
}

/// The number of bytes the spellings of the tokens take up.
fn spelled_len(decl: &[Frag]) -> usize {
    decl.iter().map(|f| f.spelling.len()).sum()
}

/// Whether the declaration has the word, as a whole whitespace-separated word.
pub(crate) fn has_word(decl: &[Frag], word: &str) -> bool {
    frag_text(decl).split_whitespace().any(|w| w == word)
}

/// Collapses every run of whitespace into one space and trims the ends.
pub(crate) fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The change in bracket depth that a character causes. A `>` right after `-` is an arrow, not a
/// closing bracket. This scanner stays local rather than using the core `Brackets`: Swift's `<=>`
/// operator needs its `>` to close, which the core arrow rule (`->` and `=>`) would not allow, and
/// declaration text does not treat quotes as literals.
fn delta(prev: Option<char>, c: char) -> i32 {
    match c {
        '(' | '[' | '{' | '<' => 1,
        ')' | ']' | '}' => -1,
        '>' if prev != Some('-') => -1,
        _ => 0,
    }
}

/// The index a bracket-aware scan stopped at, or `None` when it ran to the end.
fn stopped_at(flow: ControlFlow<usize, Scan>) -> Option<usize> {
    match flow {
        Break(at) => Some(at),
        Continue(_) => None,
    }
}

/// The byte index of the first occurrence of `pat` that is outside every bracket.
pub(crate) fn find_top(s: &str, pat: &str) -> Option<usize> {
    stopped_at(
        s.char_indices()
            .try_fold((0, None), |(depth, prev): Scan, (i, c)| {
                match depth == 0 && s[i..].starts_with(pat) {
                    true => Break(i),
                    false => Continue((depth + delta(prev, c), Some(c))),
                }
            }),
    )
}

/// Splits on `sep` where it is outside every bracket, trimming each piece. The last piece is kept
/// when it is non-empty or follows a separator, so empty text gives no pieces. The core
/// `parameter_parts` drops empty pieces; this keeps them, because a parameter's position counts
/// them, and it trims each piece, which the core `Brackets::split_top` does not.
pub(crate) fn split_top(s: &str, sep: char) -> Vec<String> {
    let (_, _, start, pieces) = s.char_indices().fold(
        (0i32, None::<char>, 0usize, Vec::<String>::new()),
        |(depth, prev, start, pieces), (i, c)| {
            let cut = depth == 0 && c == sep;
            let pieces = match cut {
                true => pieces
                    .into_iter()
                    .chain(once(s[start..i].trim().to_string()))
                    .collect(),
                false => pieces,
            };
            let start = if cut { i + c.len_utf8() } else { start };
            (depth + delta(prev, c), Some(c), start, pieces)
        },
    );
    let last = s[start..].trim().to_string();
    let keep_last = !last.is_empty() || !pieces.is_empty();
    pieces
        .into_iter()
        .chain(keep_last.then_some(last))
        .collect()
}

/// The keywords that introduce a declaration of the given `swift.*` kind.
pub(crate) fn introducers(kind: &str) -> &'static [&'static str] {
    match kind {
        "swift.struct" => &["struct"],
        "swift.class" => &["class", "actor"],
        "swift.enum" => &["enum"],
        "swift.protocol" => &["protocol"],
        "swift.typealias" => &["typealias"],
        "swift.enum.case" => &["case"],
        "swift.init" => &["init"],
        "swift.method" | "swift.type.method" | "swift.func" | "swift.func.op" => &["func"],
        "swift.property" | "swift.type.property" | "swift.var" | "swift.ivar" => &["var", "let"],
        "swift.subscript" | "swift.type.subscript" => &["subscript"],
        "swift.associatedtype" => &["associatedtype"],
        "swift.macro" => &["macro"],
        "swift.deinit" => &["deinit"],
        "swift.extension" => &["extension"],
        _ => &[],
    }
}

/// The index of the keyword token that introduces the declaration, or `None` when no keyword of the
/// symbol's kind is present.
pub(crate) fn intro_index(s: &Sym) -> Option<usize> {
    let set = introducers(&s.kind.identifier);
    s.decl
        .iter()
        .position(|f| f.kind == "keyword" && set.contains(&f.spelling.as_str()))
}

/// Maps each type name a symbol's declaration uses to its USR, or to [`TYPE_PARAM`] for a generic
/// parameter in scope (its own, or one of an enclosing type). A name the declaration types itself
/// wins over a generic parameter of the same name.
pub(crate) fn lookup(s: &Sym) -> BTreeMap<String, String> {
    let sig = s.sig.as_ref();
    let all = s
        .decl
        .iter()
        .chain(sig.into_iter().flat_map(|f| f.returns.iter()))
        .chain(
            sig.into_iter()
                .flat_map(|f| f.parameters.iter().flat_map(|p| p.decl.iter())),
        );
    let typed = all
        .filter(|f| f.kind == "typeIdentifier")
        .filter_map(|f| f.precise.as_ref().map(|p| (f.spelling.clone(), p.clone())));
    let generic = s
        .generics
        .iter()
        .flat_map(|g| g.parameters.iter().map(|p| p.name.clone()))
        .chain(s.outer_tparams.iter().cloned())
        .map(|n| (n, TYPE_PARAM.to_string()));
    // The first entry for a name wins, so the entries are inserted last to first.
    typed
        .chain(generic)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

/// Builds the type reference of a written type: optional and collection forms are unwrapped into
/// their arguments, and the base name is resolved through `lookup`.
pub(crate) fn make_type(
    text: &str,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> TypeRef {
    let text = norm(text);
    let (core, suffix_nullable) = match text.strip_suffix('?').or_else(|| text.strip_suffix('!')) {
        Some(c) => (c.trim().to_string(), true),
        None => (text.clone(), false),
    };
    let array = core.strip_prefix('[').and_then(|c| c.strip_suffix(']'));
    let generic = core
        .ends_with('>')
        .then(|| core.find('<'))
        .flatten()
        .map(|lt| {
            (
                core[..lt].to_string(),
                core[lt + 1..core.len() - 1].to_string(),
            )
        });
    let (base, args, builtin, optional) = match (array, generic) {
        (Some(inner), _) => {
            let args = match find_top(inner, " : ") {
                Some(p) => vec![
                    make_type(&inner[..p], lookup, ids, own),
                    make_type(&inner[p + 3..], lookup, ids, own),
                ],
                None => vec![make_type(inner, lookup, ids, own)],
            };
            (String::new(), args, true, false)
        }
        (None, Some((base, inner))) => {
            let args = split_top(&inner, ',')
                .iter()
                .map(|a| make_type(a, lookup, ids, own))
                .collect();
            let optional = base == "Optional";
            (base, args, false, optional)
        }
        (None, None) => (core.clone(), vec![], false, false),
    };
    let name = base
        .trim_start_matches("any ")
        .trim_start_matches("some ")
        .trim_start_matches("inout ")
        .trim();
    let resolved = (!name.is_empty()).then(|| lookup.get(name)).flatten();
    let origin = match resolved {
        Some(usr) if usr == TYPE_PARAM => Origin::TypeParam,
        Some(usr) => classify(usr, own),
        None if matches!(name, "Any" | "AnyObject") => Origin::Builtin,
        None if builtin => Origin::Builtin,
        None => Origin::Unknown,
    };
    let target = resolved
        .filter(|usr| *usr != TYPE_PARAM)
        .and_then(|usr| ids.get(usr).cloned());
    TypeRef {
        origin,
        target,
        args,
        nullable: Some(suffix_nullable || optional),
        ..TypeRef::text(text)
    }
}

/// Origin of a referenced USR. `own` is the package: every module analysed in this run. A type from
/// a module in `own` is `Internal` even when its declaration is not in the input. Any other named
/// module is `External`, and the Swift standard library (`Swift`, or USRs with no module prefix) is
/// `Builtin`.
pub(crate) fn classify(usr: &str, own: &BTreeSet<String>) -> Origin {
    let Some(rest) = usr.strip_prefix("s:").or_else(|| usr.strip_prefix("c:")) else {
        return Origin::Unknown;
    };
    if usr.starts_with("c:") {
        return Origin::External;
    }
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Origin::Builtin;
    }
    let n: usize = digits.parse().unwrap_or(0);
    let module: String = rest[digits.len()..].chars().take(n).collect();
    if module == "Swift" {
        Origin::Builtin
    } else if own.contains(&module) {
        Origin::Internal
    } else {
        Origin::External
    }
}

/// Best-effort name from a simple USR such as `s:18TestcontainersCore18WaitStrategyTargetP`:
/// length-prefixed identifiers joined by dots. Needs at least two identifiers to produce a name.
pub(crate) fn demangle(usr: &str) -> Option<String> {
    let parts = demangled_parts(usr.strip_prefix("s:")?)?;
    (parts.len() >= 2).then(|| parts.join("."))
}

/// The length-prefixed identifiers at the front of a mangled name, in order.
fn demangled_parts(rest: &str) -> Option<Vec<String>> {
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return Some(vec![]);
    }
    let n: usize = digits.parse().ok()?;
    let body = rest.get(digits.len()..digits.len() + n)?;
    let tail = &rest[digits.len() + n..];
    demangled_parts(tail).map(|parts| once(body.to_string()).chain(parts).collect())
}

/// What follows a callable's parameter list: whether it is `async` or `rethrows`, its thrown types
/// and its return type.
pub(crate) struct Tail {
    /// Whether the declaration is `async`.
    pub(crate) is_async: bool,
    /// Whether the declaration is `rethrows`.
    pub(crate) rethrows: bool,
    /// The thrown types: `any Error` for a plain `throws`, the written type for typed throws.
    pub(crate) throws: Vec<TypeRef>,
    /// The return type, when one is written.
    pub(crate) returns: Option<TypeRef>,
}

/// The tail of a declaration with nothing after its parameters.
pub(crate) fn empty_tail() -> Tail {
    Tail {
        is_async: false,
        rethrows: false,
        throws: vec![],
        returns: None,
    }
}

/// Reads `[async] [throws|rethrows[(T)]] [-> R] [where ...]`, the text after the parameter list.
pub(crate) fn parse_tail(
    after: &str,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> Tail {
    let (pre, ret_part) = match find_top(after, "->") {
        Some(p) => (&after[..p], Some(after[p + 2..].trim())),
        None => (after, None),
    };
    let pre_nowhere = find_top(pre, "where ").map_or(pre, |p| &pre[..p]);
    let thrown = ["rethrows", "throws"]
        .iter()
        .find_map(|&kw| pre_nowhere.find(kw).map(|p| (kw, p)));
    let throws = match thrown {
        Some((kw, p)) => vec![thrown_type(&pre_nowhere[p + kw.len()..], lookup, ids, own)],
        None => vec![],
    };
    let returns = ret_part
        .map(|r| norm(find_top(r, " where ").map_or(r, |p| &r[..p])))
        .filter(|r| !r.is_empty())
        .map(|r| make_type(&r, lookup, ids, own));
    Tail {
        is_async: pre_nowhere
            .split(|c: char| !c.is_alphanumeric())
            .any(|w| w == "async"),
        rethrows: matches!(thrown, Some(("rethrows", _))),
        throws,
        returns,
    }
}

/// The thrown type that follows `throws` or `rethrows`: the parenthesised type, or `any Error`
/// for a plain throw.
fn thrown_type(
    after_kw: &str,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> TypeRef {
    let inner = after_kw
        .trim_start()
        .strip_prefix('(')
        .and_then(|inner| inner.find(')').map(|e| &inner[..e]));
    match inner {
        Some(inner) => make_type(inner.trim(), lookup, ids, own),
        None => TypeRef::text("any Error"),
    }
}

/// The parameters and tail of a callable-like declaration, read from the symbol alone.
pub(crate) fn parse_callable(s: &Sym, text: &str) -> Option<(Vec<Param>, Tail)> {
    let (params, tail, _) = parse_callable_full(s, text, &BTreeMap::new(), &BTreeSet::new())?;
    Some((params, tail))
}

/// The parameters, the tail and the call-site argument labels of a callable declaration.
///
/// Returns `None` for a kind that cannot take parameters, or when the parentheses do not close.
/// A declaration with no parameter list gives empty parameters and a plain tail.
pub(crate) fn parse_callable_full(
    s: &Sym,
    text: &str,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> Option<(Vec<Param>, Tail, Vec<String>)> {
    let kind = s.kind.identifier.as_str();
    if !matches!(
        kind,
        "swift.method"
            | "swift.type.method"
            | "swift.func"
            | "swift.func.op"
            | "swift.init"
            | "swift.subscript"
            | "swift.type.subscript"
            | "swift.enum.case"
            | "swift.macro"
    ) {
        return None;
    }
    let idx = intro_index(s)?;
    let intro_end = spelled_len(&s.decl[..=idx]);
    let Some(open) = params_open(s, text, intro_end) else {
        return Some((vec![], empty_tail(), vec![]));
    };
    let close = closing_paren(text, open)?;
    let lookup = lookup(s);
    let inner = &text[open + 1..close];
    let after = text[close + 1..].trim();
    let (params, labels) = parse_params(inner, &lookup, ids, own);
    let tail = parse_tail(after, &lookup, ids, own);
    Some((params, tail, labels))
}

/// The byte index of the `(` that opens the parameter list, after the introducer keyword. Only
/// text-kind tokens count, so an operator name is not mistaken for a generic bracket.
fn params_open(s: &Sym, text: &str, intro_end: usize) -> Option<usize> {
    let mask: Vec<bool> = s
        .decl
        .iter()
        .flat_map(|f| repeat_n(f.kind == "text", f.spelling.len()))
        .collect();
    stopped_at(text[intro_end..].char_indices().try_fold(
        (0, None),
        |(depth, prev): Scan, (i, c)| {
            let at = intro_end + i;
            let plain = mask.get(at).copied().unwrap_or(false);
            match (plain, c) {
                (true, '(') if depth == 0 => Break(at),
                (true, '<') => Continue((depth + 1, Some(c))),
                (true, '>') if prev != Some('-') => Continue((depth - 1, Some(c))),
                _ => Continue((depth, Some(c))),
            }
        },
    ))
}

/// The byte index of the `)` that closes the parenthesis opened at `open`.
fn closing_paren(text: &str, open: usize) -> Option<usize> {
    stopped_at(
        text[open..]
            .char_indices()
            .try_fold((0, None), |(depth, prev): Scan, (i, c)| {
                let next = depth + delta(prev, c);
                match next {
                    0 => Break(open + i),
                    _ => Continue((next, Some(c))),
                }
            }),
    )
}

/// Reads every parameter in the list, with its call-site label, in order. An empty chunk is skipped
/// but still counts toward the positions of the chunks after it.
fn parse_params(
    inner: &str,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> (Vec<Param>, Vec<String>) {
    split_top(inner, ',')
        .into_iter()
        .enumerate()
        .filter(|(_, chunk)| !chunk.is_empty())
        .map(|(i, chunk)| parse_param(&chunk, i, lookup, ids, own))
        .unzip()
}

/// Reads one parameter chunk, such as `_ value: Int = 0`, and returns it with its call-site label.
///
/// A parameter with no written name gets `_<position>` as its name and `_` as its label. The kind
/// follows the label and the type: `...` is variadic, `inout` by reference, a function type a
/// block, an unlabelled one positional and anything else keyword-only.
fn parse_param(
    chunk: &str,
    i: usize,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> (Param, String) {
    let (names, rest) = match find_top(chunk, ":") {
        Some(p) => (chunk[..p].trim(), chunk[p + 1..].trim()),
        None => ("", chunk.trim()),
    };
    let (label, name) = match names.split_whitespace().collect::<Vec<_>>().as_slice() {
        [] => ("_".to_string(), format!("_{i}")),
        [one] => (one.to_string(), one.to_string()),
        [a, b, ..] => (a.to_string(), b.to_string()),
    };
    let (ty_raw, default) = match find_top(rest, " = ") {
        Some(p) => (rest[..p].trim(), Some(rest[p + 3..].trim().to_string())),
        None => (rest, None),
    };
    let (after_inout, is_inout) = match ty_raw.strip_prefix("inout ") {
        Some(r) => (r.trim(), true),
        None => (ty_raw, false),
    };
    let (ty_text, variadic) = match after_inout.strip_suffix("...") {
        Some(r) => (r.trim(), true),
        None => (after_inout, false),
    };
    let kind = if variadic {
        ParamKind::Variadic
    } else if is_inout {
        ParamKind::ByRef
    } else if is_closure(ty_text) {
        ParamKind::Block
    } else if label == "_" {
        ParamKind::PositionalOnly
    } else {
        ParamKind::KeywordOnly
    };
    let ty = (!ty_text.is_empty()).then(|| make_type(ty_text, lookup, ids, own));
    let param = Param {
        name,
        kind,
        ty,
        optional: default.is_some(),
        default,
    };
    (param, label)
}

/// Whether a parameter type is a function type, which the snapshot calls a block. Attributes such
/// as `@escaping` and optional marks are ignored.
fn is_closure(t: &str) -> bool {
    let t = strip_attributes(t.trim()).trim_end_matches(['?', '!']);
    find_top(t, "->").is_some()
        || find_top(t.trim_start_matches('(').trim_end_matches(')'), "->").is_some()
}

/// The type text after any leading `@attribute` words.
fn strip_attributes(t: &str) -> &str {
    match t.strip_prefix('@') {
        Some(r) => strip_attributes(r.split_once(' ').map(|x| x.1).unwrap_or("").trim()),
        None => t,
    }
}

/// The `?` or `!` that makes an initializer failable, read from the text after its keyword.
pub(crate) fn failable(s: &Sym, text: &str, intro: Option<usize>) -> Option<char> {
    let start = spelled_len(&s.decl[..=intro?]);
    match text[start..].trim_start().chars().next() {
        Some(c @ ('?' | '!')) => Some(c),
        _ => None,
    }
}

/// The raw value of an enum case, the text after `=` in its declaration.
pub(crate) fn enum_value(s: &Sym, text: &str, intro: Option<usize>) -> Option<String> {
    let start = spelled_len(&s.decl[..=intro?]);
    let p = find_top(&text[start..], " = ")?;
    Some(norm(&text[start + p + 3..]))
}

/// The type text of a property or variable declaration: what follows the first `:` after the
/// introducer, without a `where` clause, an accessor block or an initial value.
pub(crate) fn property_type(s: &Sym, text: &str) -> Option<String> {
    let idx = intro_index(s)?;
    let rest = &text[spelled_len(&s.decl[..=idx])..];
    let p = find_top(rest, ":")?;
    let ty = rest[p + 1..].trim();
    let ty = find_top(ty, " where ").map_or(ty, |w| ty[..w].trim());
    let ty = find_top(ty, " {").map_or(ty, |b| ty[..b].trim());
    let ty = find_top(ty, " = ").map_or(ty, |b| ty[..b].trim());
    Some(norm(ty))
}

/// The generic parameter tokens (`<T, U>`) and the `where` clause, which DocC writes in full
/// (`where T : Hashable`, `where T == U`). `None` when neither is present.
pub(crate) fn generics_of(decl: &[Frag]) -> Option<Generics> {
    let generic = "genericParameter";
    let spellings: Vec<&str> = decl
        .iter()
        .filter(|f| f.kind == generic)
        .map(|f| f.spelling.as_str())
        .collect();
    let names: Vec<&str> = spellings
        .iter()
        .enumerate()
        .filter(|(i, n)| !spellings[..*i].contains(*n))
        .map(|(_, n)| *n)
        .collect();
    let constraints: Vec<GConstraint> = frag_text(decl)
        .split_once(" where ")
        .map(|(_, clause)| clause.split(", ").filter_map(constraint).collect())
        .unwrap_or_default();
    if names.is_empty() && constraints.is_empty() {
        return None;
    }
    let parameters = names
        .iter()
        .enumerate()
        .map(|(i, n)| GParam {
            name: n.to_string(),
            index: i as u64,
            depth: 0,
        })
        .collect();
    Some(Generics {
        parameters,
        constraints,
    })
}

/// One requirement of a `where` clause: `T : Hashable` is a conformance, `T == U` a same-type
/// requirement.
fn constraint(text: &str) -> Option<GConstraint> {
    let (kind, lhs, rhs) = match text.split_once(" == ") {
        Some((l, r)) => ("sameType", l, r),
        None => {
            let (l, r) = text.split_once(" : ")?;
            ("conformance", l, r)
        }
    };
    Some(GConstraint {
        kind: kind.into(),
        lhs: lhs.trim().into(),
        rhs: rhs.trim().into(),
    })
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
