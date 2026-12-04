//! Reads C# declaration text and DocFX signatures: keywords, brackets and argument splits, leading
//! attributes, names, displayed type text, parameters, return types, and the CLR names, generic
//! constraints and property accessors a declaration gives.

use crate::languages::dotnet::model::{AttrArg, Lang, Links, RawAttr, Syntax};
use crate::model::Visibility;

/// The access keywords a C# declaration may start with.
pub(crate) const VIS: &[&str] = &["public", "protected", "internal", "private"];

/// The modifier keywords a C# declaration may carry.
pub(crate) const MODS: &[&str] = &[
    "static", "abstract", "virtual", "override", "sealed", "const", "readonly", "new", "extern",
    "partial", "async", "unsafe", "volatile", "required", "file", "ref",
];

/// Common value types, so a missing `?` on them is not read as not-annotated.
pub(crate) const VALUE_TYPES: &[&str] = &[
    "System.Boolean",
    "System.Byte",
    "System.SByte",
    "System.Char",
    "System.Decimal",
    "System.Double",
    "System.Single",
    "System.Int16",
    "System.Int32",
    "System.Int64",
    "System.UInt16",
    "System.UInt32",
    "System.UInt64",
    "System.Int128",
    "System.UInt128",
    "System.IntPtr",
    "System.UIntPtr",
    "System.Half",
    "System.Guid",
    "System.DateTime",
    "System.DateTimeOffset",
    "System.TimeSpan",
    "System.DateOnly",
    "System.TimeOnly",
    "System.ValueTuple",
    "System.Nullable",
    "System.Void",
];

/// Where a scan of C# text stands before a character: its bracket depth, whether it is inside a
/// string literal, and whether the last string character was an escape.
#[derive(Clone, Copy, Default)]
struct Scan {
    /// The bracket depth.
    depth: i32,
    /// Whether the scan is inside a string literal.
    in_str: bool,
    /// Whether the last character inside a string was a backslash.
    escaped: bool,
}

impl Scan {
    /// The state after `c`. Inside a string only quotes and escapes matter; outside one, `delta`
    /// gives how much `c` changes the bracket depth.
    fn after(self, c: char, delta: impl Fn(char) -> i32) -> Scan {
        if self.in_str {
            Scan {
                in_str: c != '"' || self.escaped,
                escaped: !self.escaped && c == '\\',
                ..self
            }
        } else {
            Scan {
                in_str: c == '"',
                depth: self.depth + delta(c),
                escaped: false,
                ..self
            }
        }
    }
}

/// Each character of `s` with its byte index and the scan state before it.
fn before_each(s: &str, delta: impl Fn(char) -> i32 + Copy) -> Vec<(usize, char, Scan)> {
    s.char_indices()
        .scan(Scan::default(), |state, (i, c)| {
            let before = *state;
            *state = before.after(c, delta);
            Some((i, c, before))
        })
        .collect()
}

/// How much a C# character changes the bracket depth: `<`, `(`, `[` and `{` open, and their
/// closers close.
fn bracket_delta(c: char) -> i32 {
    match c {
        '<' | '(' | '[' | '{' => 1,
        '>' | ')' | ']' | '}' => -1,
        _ => 0,
    }
}

/// The declaration text after its leading `[...]` attribute lists.
pub(crate) fn skip_attrs(s: &str) -> &str {
    let s = s.trim_start();
    match s
        .starts_with('[')
        .then(|| close_index(s, '[', ']'))
        .flatten()
    {
        Some(end) => skip_attrs(&s[end..]),
        None => s,
    }
}

/// The byte index just past the `close` that matches the `open` at the start of `s`, skipping
/// string literals.
pub(crate) fn close_index(s: &str, open: char, close: char) -> Option<usize> {
    let delta = move |c: char| {
        if c == open {
            1
        } else if c == close {
            -1
        } else {
            0
        }
    };
    before_each(s, delta)
        .into_iter()
        .find_map(|(i, c, before)| {
            (c == close && !before.in_str && before.after(c, delta).depth == 0)
                .then(|| i + c.len_utf8())
        })
}

/// Splits on commas that sit outside brackets and string literals. Each piece is trimmed; the
/// last piece is kept only when it has text.
pub(crate) fn split_args(s: &str) -> Vec<String> {
    let pieces: Vec<String> = before_each(s, bracket_delta)
        .split(|(_, c, before)| !before.in_str && *c == ',' && before.depth == 0)
        .map(|piece| piece.iter().map(|(_, c, _)| *c).collect())
        .collect();
    match pieces.split_last() {
        None => vec![],
        Some((last, init)) => init
            .iter()
            .map(|p| p.trim().to_string())
            .chain(
                Some(last.trim())
                    .filter(|l| !l.is_empty())
                    .map(str::to_string),
            )
            .collect(),
    }
}

/// The byte index of the first `=` that sits outside brackets and strings and is not part of a
/// comparison or lambda operator.
pub(crate) fn top_level_eq(s: &str) -> Option<usize> {
    let marks = before_each(s, bracket_delta);
    marks.iter().enumerate().find_map(|(k, &(i, c, before))| {
        let prev = k.checked_sub(1).map_or(' ', |p| marks[p].1);
        let next = marks.get(k + 1).map_or(' ', |n| n.1);
        (c == '='
            && before.depth == 0
            && !before.in_str
            && !matches!(prev, '=' | '<' | '>' | '!')
            && next != '='
            && next != '>')
            .then_some(i)
    })
}

/// The access and modifier keywords at the front of a declaration, and the text after them.
/// `protected internal` and `private protected` are read as one access keyword.
pub(crate) fn leading(s: &str) -> (Option<String>, Vec<String>, &str) {
    leading_from(s.trim_start(), None, vec![])
}

/// The recursive step of [`leading`], with the keywords read so far.
fn leading_from<'a>(
    s: &'a str,
    vis: Option<String>,
    mods: Vec<String>,
) -> (Option<String>, Vec<String>, &'a str) {
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    let tok = &s[..end];
    if VIS.contains(&tok) {
        let after = s[end..].trim_start();
        let next_end = after.find(char::is_whitespace).unwrap_or(after.len());
        let next = &after[..next_end];
        match (tok, next) {
            ("protected", "internal") => leading_from(
                after[next_end..].trim_start(),
                Some("protected internal".into()),
                mods,
            ),
            ("private", "protected") => leading_from(
                after[next_end..].trim_start(),
                Some("private protected".into()),
                mods,
            ),
            _ => leading_from(after, Some(tok.to_string()), mods),
        }
    } else if MODS.contains(&tok) {
        let mods = mods.into_iter().chain([tok.to_string()]).collect();
        leading_from(s[end..].trim_start(), vis, mods)
    } else {
        (vis, mods, s)
    }
}

/// The parameter list of a callable declaration, or the bracketed list of an indexer.
pub(crate) fn param_list(rest: &str) -> Option<&str> {
    if let Some(i) = rest.find("this[") {
        let open = i + 4;
        let end = close_index(&rest[open..], '[', ']')?;
        return Some(&rest[open + 1..open + end - 1]);
    }
    let found = rest
        .char_indices()
        .scan((0i32, None::<char>), |state, (i, c)| {
            let (angle, prev) = *state;
            let angle = angle
                + match c {
                    '<' => 1,
                    '>' => -1,
                    _ => 0,
                };
            *state = (angle, if c.is_whitespace() { prev } else { Some(c) });
            Some((i, c, angle, prev))
        })
        .find(|&(_, c, angle, prev)| {
            c == '(' && angle == 0 && prev.is_some_and(|p| p != '(' && p != ',')
        });
    let (i, _, _, _) = found?;
    let end = close_index(&rest[i..], '(', ')')?;
    Some(&rest[i + 1..i + end - 1])
}

/// The C# text of a lang list, the one with the `csharp` language.
pub(crate) fn csharp(lang: &[Lang]) -> &str {
    lang.iter()
        .find(|l| l.lang == "csharp")
        .map_or("", |l| l.value.as_str())
}

/// The C# text of a node's syntax, empty when it has none.
pub(crate) fn content_csharp(syntax: &Option<Syntax>) -> &str {
    syntax.as_ref().map_or("", |s| csharp(&s.content))
}

/// The visibility a C# access keyword names.
pub(crate) fn vis_of(s: &str) -> Visibility {
    match s {
        "public" => Visibility::Public,
        "protected" | "protected internal" => Visibility::Protected,
        "internal" => Visibility::Internal,
        "private" | "private protected" => Visibility::Private,
        _ => Visibility::Unknown,
    }
}

/// How wide a visibility is, so the narrower of two can be picked.
pub(crate) fn rank(v: Visibility) -> u8 {
    match v {
        Visibility::Public => 3,
        Visibility::Protected => 2,
        Visibility::Internal => 1,
        _ => 0,
    }
}

/// The member name from its uid: the part after the owner, without the parameter list or the
/// generic arity, with constructors as `.ctor`.
pub(crate) fn member_name(uid: &str, owner: &str) -> String {
    let rest = uid
        .strip_prefix(owner)
        .and_then(|r| r.strip_prefix('.'))
        .unwrap_or(uid);
    let head = rest.split('(').next().unwrap_or(rest);
    match head {
        "#ctor" => ".ctor".into(),
        other => other.split('`').next().unwrap_or(other).to_string(),
    }
}

/// The id of a parameter: its CLR type, prefixed by its by-reference keyword.
pub(crate) fn param_id(modifier: &Option<String>, ty: &str) -> String {
    match modifier.as_deref() {
        Some(m @ ("ref" | "out" | "in")) => format!("{m} {ty}"),
        _ => ty.to_string(),
    }
}

/// The last segment of a type uid, without its arity; nested types lose their owner's prefix.
pub(crate) fn strip_arity(uid: &str, parent: Option<&str>) -> String {
    let own = match parent {
        Some(p) => uid
            .strip_prefix(p)
            .and_then(|r| r.strip_prefix('.'))
            .unwrap_or(uid),
        None => uid.rsplit('.').next().unwrap_or(uid),
    };
    own.split('`').next().unwrap_or(own).to_string()
}

/// Converts a DocFX uid type reference to CLR text: `{` `}` to `<` `>`, `{T}` to the name `T`,
/// and positional `` `N `` / ``` ``N ``` to the scope's names. The by-ref `@` is dropped.
pub(crate) fn clr_text(uid: &str, tps: &[String], mps: &[String]) -> String {
    let chars: Vec<char> = uid.chars().filter(|c| *c != '@').collect();
    clr_from(&chars, ' ', tps, mps)
}

/// The CLR text of the characters in `rest`, where `prev` is the last character before them.
fn clr_from(rest: &[char], prev: char, tps: &[String], mps: &[String]) -> String {
    let Some((&c, tail)) = rest.split_first() else {
        return String::new();
    };
    if c == '{' && (prev.is_alphanumeric() || matches!(prev, '_' | '.' | '`' | '>')) {
        format!("<{}", clr_from(tail, c, tps, mps))
    } else if c == '{' {
        let close = tail.iter().position(|&x| x == '}');
        let name: String = tail[..close.unwrap_or(tail.len())].iter().collect();
        let after = close.map_or(&[][..], |p| &tail[p + 1..]);
        format!(
            "{}{}",
            positional(&name, tps, mps),
            clr_from(after, '}', tps, mps)
        )
    } else if c == '}' {
        format!(">{}", clr_from(tail, c, tps, mps))
    } else if c == '`' && matches!(prev, ' ' | '(' | ',' | '<' | '{') {
        let double = tail.first() == Some(&'`');
        let digits_from = if double { &tail[1..] } else { tail };
        let digits: String = digits_from
            .iter()
            .take_while(|x| x.is_ascii_digit())
            .collect();
        let pool = if double { mps } else { tps };
        let consumed = digits.len() + if double { 2 } else { 1 };
        let text = match digits.parse::<usize>().ok().and_then(|n| pool.get(n)) {
            Some(name) => name.clone(),
            None => rest[..consumed].iter().collect(),
        };
        format!(
            "{text}{}",
            clr_from(&rest[consumed..], rest[consumed - 1], tps, mps)
        )
    } else {
        format!("{c}{}", clr_from(tail, c, tps, mps))
    }
}

/// The CLR name a positional `` `N `` or ``` ``N ``` names in the scope, or the name itself.
pub(crate) fn positional(name: &str, tps: &[String], mps: &[String]) -> String {
    let (pool, digits) = if let Some(d) = name.strip_prefix("``") {
        (mps, d)
    } else if let Some(d) = name.strip_prefix('`') {
        (tps, d)
    } else {
        return name.to_string();
    };
    digits
        .parse::<usize>()
        .ok()
        .and_then(|n| pool.get(n).cloned())
        .unwrap_or_else(|| name.to_string())
}

/// The CLR uid of a C# keyword type, or none when the word is not one.
fn keyword_clr(word: &str) -> Option<&'static str> {
    Some(match word {
        "bool" => "System.Boolean",
        "byte" => "System.Byte",
        "sbyte" => "System.SByte",
        "char" => "System.Char",
        "decimal" => "System.Decimal",
        "double" => "System.Double",
        "float" => "System.Single",
        "int" => "System.Int32",
        "uint" => "System.UInt32",
        "long" => "System.Int64",
        "ulong" => "System.UInt64",
        "short" => "System.Int16",
        "ushort" => "System.UInt16",
        "nint" => "System.IntPtr",
        "nuint" => "System.UIntPtr",
        "object" | "dynamic" => "System.Object",
        "string" => "System.String",
        "void" => "System.Void",
        _ => return None,
    })
}

/// A C# type reference: the text the page shows and the CLR uid it resolves to.
#[derive(Clone)]
pub(crate) struct Typed {
    /// The type as displayed.
    pub(crate) text: String,
    /// The CLR uid of the type.
    pub(crate) uid: String,
}

impl Typed {
    /// A displayed type with its uid resolved through the page's links and scope.
    pub(crate) fn read(text: String, links: &Links, scope: &[String]) -> Self {
        let uid = type_uid(&text, links, scope);
        Self { text, uid }
    }
}

/// Converts one displayed C# type (`Dictionary<string, List<int?>>[]`) to its CLR uid form, with
/// `{}` around type arguments. Names the page's links resolve are replaced by their uids; names
/// not resolved stay as written, and nullable markers are dropped.
pub(crate) fn type_uid(text: &str, links: &Links, scope: &[String]) -> String {
    let chars: Vec<char> = text.chars().filter(|c| *c != '?').collect();
    parse_type(&chars, 0, links, scope).0
}

/// The uid of the type at `pos`, and the position after it.
fn parse_type(chars: &[char], pos: usize, links: &Links, scope: &[String]) -> (String, usize) {
    let pos = skip_ws(chars, pos);
    let (out, pos) = if chars.get(pos) == Some(&'(') {
        let (items, next) = parse_list(chars, pos + 1, ')', links, scope);
        let out = match items.as_slice() {
            [only] => only.clone(),
            _ => format!("System.ValueTuple{{{}}}", items.join(",")),
        };
        (out, next)
    } else {
        let end = pos
            + chars[pos..]
                .iter()
                .take_while(|x| x.is_alphanumeric() || matches!(x, '_' | '.' | '@'))
                .count();
        let ident: String = chars[pos..end].iter().collect();
        if ident.is_empty() {
            return (String::new(), pos);
        }
        let base = match keyword_clr(&ident) {
            Some(k) => k.to_string(),
            None if scope.contains(&ident) => ident.clone(),
            None => links
                .get(&ident)
                .map_or_else(|| ident.clone(), str::to_string),
        };
        if chars.get(end) == Some(&'<') {
            let (args, next) = parse_list(chars, end + 1, '>', links, scope);
            let base = if base.contains('`') {
                base
            } else {
                format!("{base}`{}", args.len())
            };
            (format!("{base}{{{}}}", args.join(",")), next)
        } else {
            (base, end)
        }
    };
    array_suffix(chars, pos, out)
}

/// Appends the array brackets that follow a type, one `[...]` group at a time.
fn array_suffix(chars: &[char], pos: usize, out: String) -> (String, usize) {
    if chars.get(pos) != Some(&'[') {
        return (out, pos);
    }
    let end = chars[pos..]
        .iter()
        .position(|x| *x == ']')
        .map_or(chars.len(), |p| pos + p + 1);
    let group: String = chars[pos..end].iter().collect();
    array_suffix(chars, end, format!("{out}{group}"))
}

/// The types of a comma-separated list, up to and including the closing character.
fn parse_list(
    chars: &[char],
    pos: usize,
    close: char,
    links: &Links,
    scope: &[String],
) -> (Vec<String>, usize) {
    let pos = skip_ws(chars, pos);
    match chars.get(pos) {
        None => (vec![], pos),
        Some(&x) if x == close => (vec![], pos + 1),
        Some(',') => parse_list(chars, pos + 1, close, links, scope),
        Some(_) => {
            let (item, next) = parse_type(chars, pos, links, scope);
            let next = if next == pos { pos + 1 } else { next };
            let (rest, end) = parse_list(chars, next, close, links, scope);
            (std::iter::once(item).chain(rest).collect(), end)
        }
    }
}

/// The position of the first character at or after `pos` that is not whitespace.
fn skip_ws(chars: &[char], pos: usize) -> usize {
    pos + chars[pos.min(chars.len())..]
        .iter()
        .take_while(|c| c.is_whitespace())
        .count()
}

/// The displayed return type of a member declaration, from the text after its keywords. `None`
/// for constructors and for members without a return type.
pub(crate) fn return_text(rest: &str, kind: &str) -> Option<String> {
    let s = rest.trim();
    match kind {
        "constructor" => None,
        "operator" => {
            let i = s.find("operator ")?;
            let before = s[..i].trim();
            if before.is_empty() || before == "implicit" || before == "explicit" {
                let after = &s[i + "operator ".len()..];
                let end = after.find('(').unwrap_or(after.len());
                Some(after[..end].trim().to_string()).filter(|t| !t.is_empty())
            } else {
                Some(before.to_string())
            }
        }
        _ => {
            let s = s.strip_prefix("event ").unwrap_or(s);
            let end = s.find(['(', '{', ';', '=', '[']).unwrap_or(s.len());
            let head = s[..end].trim();
            let ty = if kind == "property" && s[end..].starts_with('[') {
                head.strip_suffix("this").unwrap_or(head).trim()
            } else {
                head.rfind(char::is_whitespace)
                    .map_or("", |i| head[..i].trim())
            };
            (!ty.is_empty()).then(|| ty.to_string())
        }
    }
}

/// One parameter of a member or delegate: its name, its modifier keyword and its type.
pub(crate) struct DocParam {
    /// The parameter name.
    pub(crate) name: String,
    /// The modifier keyword (`ref`, `this`, ...), when present.
    pub(crate) modifier: Option<String>,
    /// The parameter type.
    pub(crate) ty: Typed,
}

/// The parameters and the return type of a member; a void or constructor has no return type.
pub(crate) struct DeclSig {
    /// The parameters in declaration order.
    pub(crate) params: Vec<DocParam>,
    /// The return type, when the member has one.
    pub(crate) returns: Option<Typed>,
}

impl DeclSig {
    /// The signature of a member of kind `kind`, from the text after its keywords (`rest`).
    pub(crate) fn member(
        uid: &str,
        kind: &str,
        rest: &str,
        links: &Links,
        scope: &[String],
    ) -> Self {
        let returns = return_text(rest, kind)
            .filter(|t| t != "void")
            .map(|t| Typed::read(t, links, scope));
        Self {
            params: doc_params(uid, kind, rest, links, scope),
            returns,
        }
    }

    /// Whether the first parameter is `this`, which makes the member an extension method.
    pub(crate) fn is_extension(&self) -> bool {
        self.params
            .first()
            .is_some_and(|p| p.modifier.as_deref() == Some("this"))
    }
}

/// The parameters of a member that takes a list. Ids come from the uid where its parameter count
/// agrees with the declaration, else from the displayed types. Empty when the member takes no list.
pub(crate) fn doc_params(
    uid: &str,
    kind: &str,
    rest: &str,
    links: &Links,
    scope: &[String],
) -> Vec<DocParam> {
    let takes = matches!(kind, "constructor" | "method" | "operator")
        || (kind == "property" && rest.contains("this["));
    if !takes {
        return vec![];
    }
    let Some(items) = param_list(rest).map(split_args) else {
        return vec![];
    };
    let from_uid = member_uid_params(uid).filter(|u| u.len() == items.len());
    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let (modifier, text, name) = param_parts(item);
            let uid = match &from_uid {
                Some(u) => u[i].clone(),
                None => type_uid(&text, links, scope),
            };
            DocParam {
                name,
                modifier,
                ty: Typed { text, uid },
            }
        })
        .collect()
}

/// The parameter uids in a member uid's parameter list; `None` when the uid has none.
fn member_uid_params(uid: &str) -> Option<Vec<String>> {
    let open = uid.find('(')?;
    let close = uid.rfind(')')?;
    (close > open).then(|| split_args(&uid[open + 1..close]))
}

/// The modifier, displayed type and name of one parameter of a declaration.
fn param_parts(item: &str) -> (Option<String>, String, String) {
    let s = skip_attrs(item).trim();
    let s = top_level_eq(s).map_or(s, |e| s[..e].trim_end());
    let (modifier, s) = param_modifiers(s, None);
    let (ty, name) = match s.rfind(char::is_whitespace) {
        Some(i) => (s[..i].trim(), s[i..].trim()),
        None => ("", s),
    };
    (
        modifier,
        ty.to_string(),
        name.trim_start_matches('@').to_string(),
    )
}

/// Reads the parameter modifiers at the front of `s`; the first one found is kept.
fn param_modifiers(s: &str, modifier: Option<String>) -> (Option<String>, &str) {
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    let tok = &s[..end];
    if matches!(tok, "ref" | "out" | "in" | "params" | "this" | "scoped") {
        param_modifiers(
            s[end..].trim_start(),
            modifier.or_else(|| Some(tok.to_string())),
        )
    } else {
        (modifier, s)
    }
}

/// A delegate's `Invoke` as its declaration gives it: its uid, its C# text and its return type.
pub(crate) struct DelegateDecl {
    /// The uid of the invoke, the delegate's uid followed by `.Invoke`.
    pub(crate) uid: String,
    /// The C# text of the invoke.
    pub(crate) content: String,
    /// The displayed return type, empty when there is none.
    pub(crate) ret: String,
}

/// Reads the invoke of a delegate declaration (`public delegate void D()`); `None` when the
/// declaration has no delegate signature.
pub(crate) fn delegate_invoke(decl: &str, path: &str) -> Option<DelegateDecl> {
    let (_, _, rest) = leading(skip_attrs(decl));
    let rest = rest.strip_prefix("delegate ")?.trim_start();
    let paren = rest.find('(')?;
    let head = rest[..paren].trim();
    let ret = head
        .rfind(char::is_whitespace)
        .map_or("", |i| head[..i].trim());
    Some(DelegateDecl {
        uid: format!("{path}.Invoke"),
        content: format!("public {ret} Invoke{}", &rest[paren..]),
        ret: ret.to_string(),
    })
}

/// The attributes written in front of a declaration, in order.
pub(crate) fn leading_attrs(decl: &str) -> Vec<RawAttr> {
    let s = decl.trim_start();
    if !s.starts_with('[') {
        return vec![];
    }
    match close_index(s, '[', ']') {
        None => vec![],
        Some(end) => split_args(&s[1..end - 1])
            .iter()
            .map(|item| attr_of(item))
            .chain(leading_attrs(&s[end..]))
            .collect(),
    }
}

/// One attribute: its type name as the JSON path spells it, and its arguments as text.
fn attr_of(item: &str) -> RawAttr {
    let item = item.trim();
    let (name, args) = match item.find('(') {
        Some(i) => (
            item[..i].trim(),
            split_args(item[i + 1..].trim_end().trim_end_matches(')')),
        ),
        None => (item, vec![]),
    };
    RawAttr {
        ty: attr_type(name),
        arguments: args
            .iter()
            .map(|a| AttrArg {
                value: attr_value(a),
            })
            .collect(),
    }
}

/// The attribute name as the JSON path spells it (`System.ObsoleteAttribute`), so the existing
/// checks on attribute types apply to the declaration text too.
fn attr_type(name: &str) -> String {
    match name {
        "NullableContext" | "Nullable" | "CompilerGenerated" | "IsReadOnly" => {
            format!("System.Runtime.CompilerServices.{name}Attribute")
        }
        "Obsolete" => "System.ObsoleteAttribute".into(),
        "Flags" => "System.FlagsAttribute".into(),
        "EditorBrowsable" => "System.ComponentModel.EditorBrowsableAttribute".into(),
        "DefaultMember" => "System.Reflection.DefaultMemberAttribute".into(),
        n if n.contains('.') || n.ends_with("Attribute") => n.to_string(),
        n => format!("{n}Attribute"),
    }
}

/// An argument as text: a named argument (`error: true`) gives its value, a string loses its
/// quotes and an enum member its type name.
fn attr_value(a: &str) -> String {
    let v = match a.split_once(':') {
        Some((k, v))
            if !k.trim().is_empty()
                && k.trim().chars().all(|c| c.is_alphanumeric() || c == '_') =>
        {
            v.trim()
        }
        _ => a.trim(),
    };
    if let Some(q) = v.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
        return q.replace("\\\"", "\"");
    }
    match v.rsplit_once('.') {
        Some((_, last)) if !v.contains('"') => last.to_string(),
        _ => v.to_string(),
    }
}

/// The uid a cross-reference link points at, read from its href and its displayed text. Pages in
/// the same folder are named after the uid (generic arity `` ` `` becomes `-`), so they are exact.
/// Microsoft Learn links are lower case, so the namespace segments are capitalized and the last
/// segment takes the link text's case.
pub(crate) fn link_uid(href: &str, text: &str) -> Option<String> {
    /// The base of the Microsoft Learn API reference links.
    const LEARN: &str = "https://learn.microsoft.com/dotnet/api/";
    let href = href.split('#').next().unwrap_or("");
    if let Some(path) = href.strip_prefix(LEARN) {
        return learn_uid(path, text);
    }
    if href.contains("://") {
        return None;
    }
    let stem = href.strip_suffix(".html")?;
    let (stem, arity) = split_arity(stem);
    Some(format!("{stem}{arity}"))
}

/// The uid of a Microsoft Learn link path, see [`link_uid`].
fn learn_uid(path: &str, text: &str) -> Option<String> {
    let (stem, arity) = split_arity(path);
    let segs: Vec<&str> = stem.split('.').collect();
    let (last, namespace) = segs.split_last()?;
    let last = if last.eq_ignore_ascii_case(text) {
        text.to_string()
    } else {
        capitalize(last)
    };
    let parts: Vec<String> = namespace
        .iter()
        .map(|s| capitalize(s))
        .chain([format!("{last}{arity}")])
        .collect();
    Some(parts.join("."))
}

/// Splits `Name-2` into `Name` and the arity `` `2 ``; a name without a numeric suffix keeps an
/// empty arity.
fn split_arity(s: &str) -> (&str, String) {
    match s.rsplit_once('-') {
        Some((base, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => {
            (base, format!("`{n}"))
        }
        _ => (s, String::new()),
    }
}

/// The text with its first character upper-cased.
fn capitalize(s: &str) -> String {
    s.chars().next().map_or_else(String::new, |f| {
        f.to_uppercase().chain(s.chars().skip(1)).collect()
    })
}

/// A C# parameter read from its declaration text: its modifier, receiver flag and default value.
#[derive(Default, Clone)]
pub(crate) struct CParam {
    /// The modifier keyword (`ref`, `out`, `in`, `params`), when present.
    pub(crate) modifier: Option<String>,
    /// The default value as written, when the parameter has one.
    pub(crate) default: Option<String>,
    /// Whether the parameter is the receiver of an extension method.
    pub(crate) this: bool,
}

/// One parameter of the C# text: its modifier, receiver flag and default value.
pub(crate) fn c_param(item: &str) -> CParam {
    let s = skip_attrs(item).trim();
    let (modifier, this, rest) = c_param_head(s, None, false);
    CParam {
        modifier,
        this,
        default: top_level_eq(rest).map(|eq| rest[eq + 1..].trim().to_string()),
    }
}

/// Reads the keywords at the front of a parameter: the first by-reference modifier, and the
/// `this`, `scoped` and `readonly` keywords, which are consumed without a value.
fn c_param_head(s: &str, modifier: Option<String>, this: bool) -> (Option<String>, bool, &str) {
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    let tok = &s[..end];
    match tok {
        "ref" | "out" | "in" | "params" if modifier.is_none() => {
            c_param_head(s[end..].trim_start(), Some(tok.to_string()), this)
        }
        "this" => c_param_head(s[end..].trim_start(), modifier, true),
        "scoped" | "readonly" => c_param_head(s[end..].trim_start(), modifier, this),
        _ => (modifier, this, s),
    }
}

/// The `where T : a, b where U : c` clauses, as (parameter name, constraints).
pub(crate) fn where_clauses(rest: &str) -> Vec<(String, Vec<String>)> {
    let Some(i) = rest.find("where ") else {
        return vec![];
    };
    rest[i + 6..]
        .split(" where ")
        .filter_map(|clause| {
            let (name, bounds) = clause.split_once(':')?;
            let bounds = split_args(bounds)
                .into_iter()
                .filter(|b| !b.is_empty())
                .collect();
            Some((name.trim().to_string(), bounds))
        })
        .collect()
}

/// The `<...>` that directly follows a type name, with its `in` or `out` variance per parameter.
pub(crate) fn type_variance(rest: &str) -> Vec<Option<String>> {
    let after_kw = rest.split_once(' ').map_or("", |(_, r)| r).trim_start();
    let name_len = after_kw
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(after_kw.len());
    let generics = &after_kw[name_len..];
    if !generics.starts_with('<') {
        return vec![];
    }
    let Some(end) = close_index(generics, '<', '>') else {
        return vec![];
    };
    split_args(&generics[1..end - 1])
        .iter()
        .map(|p| {
            if p.starts_with("in ") {
                Some("in".to_string())
            } else if p.starts_with("out ") {
                Some("out".to_string())
            } else {
                None
            }
        })
        .collect()
}

/// The enum's underlying type from `enum Name : byte`, as a CLR name.
pub(crate) fn enum_underlying(rest: &str) -> String {
    let head = rest.split('{').next().unwrap_or(rest);
    let Some((_, under)) = head.split_once(':') else {
        return "System.Int32".into();
    };
    match under.trim() {
        "byte" => "System.Byte",
        "sbyte" => "System.SByte",
        "short" => "System.Int16",
        "ushort" => "System.UInt16",
        "uint" => "System.UInt32",
        "long" => "System.Int64",
        "ulong" => "System.UInt64",
        _ => "System.Int32",
    }
    .into()
}

/// The accessor visibility of a property: its getter, its setter and whether the setter is
/// `init`. A missing accessor gives `None`; an accessor with no keyword takes the property's
/// visibility.
pub(crate) fn accessors(rest: &str, prop_vis: &str) -> (Option<String>, Option<String>, bool) {
    let Some(open) = rest.find('{') else {
        return (None, None, false);
    };
    let close = rest.rfind('}').unwrap_or(rest.len());
    rest[open + 1..close]
        .split(';')
        .fold((None, None, false), |(getter, setter, init), stmt| {
            let toks: Vec<&str> = stmt.split_whitespace().collect();
            match toks.last() {
                None => (getter, setter, init),
                Some(last) => {
                    let vis = toks
                        .iter()
                        .find(|t| VIS.contains(t))
                        .map_or_else(|| prop_vis.to_string(), |t| t.to_string());
                    match *last {
                        "get" => (Some(vis), setter, init),
                        "set" => (getter, Some(vis), init),
                        "init" => (getter, Some(vis), true),
                        _ => (getter, setter, init),
                    }
                }
            }
        })
}
