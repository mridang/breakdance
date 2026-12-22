//! Go declaration text read into its parts: a function or method with its receiver, type
//! parameters, parameters and results; a named type with its shape; and the names a constant or
//! variable declaration gives. Type text is kept as written, to be qualified by `types`.

use super::fold;
use crate::base::html::{Brackets, collapse_whitespace};
use std::iter::once;

/// A piece of declaration text, read with Go's brackets and identifiers.
#[derive(Clone, Copy)]
pub(crate) struct Code<'a>(pub(crate) &'a str);

impl<'a> Code<'a> {
    /// Round, square and curly brackets, with no string literals: struct tags never reach a scan.
    const BRACKETS: Brackets = Brackets {
        pairs: &[('(', ')'), ('[', ']'), ('{', '}')],
        quotes: &[],
        arrows: &[],
    };

    /// The byte offset of the first whitespace outside every bracket.
    fn top_space(self) -> Option<usize> {
        let starts = Self::BRACKETS.top_starts(self.0);
        starts
            .into_iter()
            .find(|&at| self.0[at..].starts_with(char::is_whitespace))
    }

    /// The byte offset of the first `pat` outside every bracket.
    fn find_top(self, pat: &str) -> Option<usize> {
        Self::BRACKETS.find_top(self.0, pat)
    }

    /// The identifier the text starts with, empty when it starts with anything else.
    fn ident(self) -> &'a str {
        let end = self.0.find(|c: char| !(c.is_alphanumeric() || c == '_'));
        &self.0[..end.unwrap_or(self.0.len())]
    }

    /// True when the whole text is one identifier that does not start with a digit.
    fn is_ident(self) -> bool {
        !self.0.is_empty()
            && !self.0.starts_with(|c: char| c.is_ascii_digit())
            && self.ident() == self.0
    }

    /// The parts between the top-level separators, trimmed, with empty parts dropped.
    pub(crate) fn split(self, sep: char) -> Vec<String> {
        Self::BRACKETS.split_trimmed(self.0, sep, false)
    }

    /// The byte offset of the bracket that closes the one at `open`. Only brackets of its own
    /// kind are counted, so a stray `(` in a struct body does not hide the closing `}`.
    pub(crate) fn close(self, open: usize) -> Option<usize> {
        let bracket = self.0[open..].chars().next()?;
        let pair = Self::BRACKETS.pairs.iter().find(|(o, _)| *o == bracket)?;
        let own = Brackets {
            pairs: std::slice::from_ref(pair),
            ..Self::BRACKETS
        };
        own.matching_close(self.0, open)
    }

    /// The text on one line: each line is trimmed, a `//` comment is dropped, and the lines of a
    /// body are joined by `; ` the way Go joins statements, with no separator after an opening
    /// brace or before a closing one. A constraint such as
    /// `interface {` / `fmt.Stringer` / `Len() int` / `}` reads `interface { fmt.Stringer; Len() int }`.
    pub(crate) fn one_line(self) -> String {
        let lines = self.0.lines();
        let lines = lines.map(|line| line.split("//").next().unwrap_or("").trim());
        lines
            .filter(|line| !line.is_empty())
            .fold(String::new(), |out, line| {
                let joiner = match () {
                    _ if out.is_empty() => "",
                    _ if out.ends_with(['{', '(', '[']) || line.starts_with(['}', ')', ']']) => " ",
                    _ => "; ",
                };
                out + joiner + line
            })
    }

    /// The text with the parameter and result names of every `func(...)` type dropped, since the
    /// names are not part of a function type: `func(a, b int) (n int)` is `func(int, int) (int)`.
    pub(crate) fn without_func_names(self) -> String {
        let text = self.0;
        let mut out = String::new();
        let mut at = 0;
        while let Some(found) = text[at..].find("func(") {
            let start = at + found;
            let open = start + "func".len();
            let boundary = text[..start]
                .chars()
                .next_back()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'));
            let Some(close) = Code(text).close(open).filter(|_| boundary) else {
                out.push_str(&text[at..open + 1]);
                at = open + 1;
                continue;
            };
            out.push_str(&text[at..open]);
            out.push('(');
            out.push_str(&Self::unnamed_list(&text[open + 1..close]));
            out.push(')');
            at = close + 1;
            let rest = &text[at..];
            let trimmed = rest.trim_start();
            if trimmed.starts_with('(') {
                let skipped = rest.len() - trimmed.len();
                if let Some(end) = Code(rest).close(skipped) {
                    let list = Self::unnamed_list(&rest[skipped + 1..end]);
                    // One result needs no parentheses, named or not.
                    match Code(&list).split(',').len() == 1 && !list.is_empty() {
                        true => out.push_str(&format!("{}{list}", &rest[..skipped])),
                        false => out.push_str(&format!("{}({list})", &rest[..skipped])),
                    }
                    at += end + 1;
                }
            }
        }
        out.push_str(&text[at..]);
        out
    }

    /// A parameter or result list's inside as `(` has it, with each name dropped. A name stands
    /// before its type, or alone when the next name's type is shared: `a, b int`.
    fn unnamed_list(list: &str) -> String {
        let items = Code(list).split(',');
        let split = |item: &String| {
            let text = Code(item);
            let space = text.top_space()?;
            let (name, ty) = (item[..space].trim(), item[space..].trim());
            let keyword = ["chan", "map", "func", "struct", "interface"].contains(&name);
            (Code(name).is_ident() && !keyword && !ty.is_empty()).then_some(ty.to_string())
        };
        let named = items.iter().any(|item| split(item).is_some());
        let mut shared = String::new();
        let mut types: Vec<String> = items
            .iter()
            .rev()
            .map(|item| match (named, split(item)) {
                (true, Some(ty)) => {
                    shared = ty.clone();
                    ty
                }
                (true, None) if Code(item).is_ident() => shared.clone(),
                _ => item.clone(),
            })
            .collect();
        types.reverse();
        let types: Vec<String> = types
            .iter()
            .map(|ty| Code(ty).without_func_names())
            .collect();
        types.join(", ")
    }

    /// The contents of the bracket the text opens with, and the text after its close. None when
    /// the text opens with no bracket, or the bracket never closes.
    fn group(self) -> Option<(&'a str, &'a str)> {
        let close = self
            .close(0)
            .filter(|_| self.0.starts_with(['(', '[', '{']))?;
        Some((&self.0[1..close], &self.0[close + 1..]))
    }

    /// The text without its line comment, trimmed. A `//` after a backquote is in a struct tag.
    fn uncommented(self) -> &'a str {
        match self.0.find("//") {
            Some(at) if !self.0[..at].contains('`') => self.0[..at].trim(),
            _ => self.0.trim(),
        }
    }

    /// The body of a block as one line per member: a line that opens more brackets than it
    /// closes runs on into the next, and comments and empty lines are dropped.
    fn lines(self) -> Vec<String> {
        let (pending, _, lines) = self
            .0
            .lines()
            .map(|line| Code(line).uncommented())
            .filter(|line| !line.is_empty())
            .fold(
                (String::new(), 0, vec![]),
                |(pending, depth, lines), line| {
                    let joined = match pending.is_empty() {
                        true => line.to_string(),
                        false => format!("{pending} {line}"),
                    };
                    let count = |marks: [char; 2]| line.matches(marks).count() as i32;
                    let depth = depth + count(['{', '(']) - count(['}', ')']);
                    match depth > 0 {
                        true => (joined, depth, lines),
                        false => (
                            String::new(),
                            0,
                            lines.into_iter().chain([joined]).collect(),
                        ),
                    }
                },
            );
        lines
            .into_iter()
            .chain(Some(pending).filter(|line| !line.is_empty()))
            .map(|line| Code(&line).uncommented().to_string())
            .filter(|line| !line.is_empty())
            .collect()
    }

    /// The comma-separated names the text starts with, and the text after them.
    fn names(self) -> (Vec<String>, &'a str) {
        let word = self.ident();
        let after = self.0[word.len()..].trim_start();
        match (word.is_empty(), after.strip_prefix(',')) {
            (true, _) => (vec![], self.0),
            (false, Some(more)) => {
                let (names, rest) = Code(more.trim_start()).names();
                (once(word.to_string()).chain(names).collect(), rest)
            }
            (false, None) => (vec![word.to_string()], after),
        }
    }

    /// The entries of a parameter, result or type parameter list. In a list that names its
    /// entries, a name without a type shares the type of the next entry that has one.
    fn params(self) -> Vec<Named> {
        let pieces: Vec<Named> = self.split(',').iter().map(|p| Named::piece(p)).collect();
        let named = pieces
            .iter()
            .any(|p| !p.name.is_empty() && !p.ty.is_empty());
        let typed = |p: &&Named| !p.name.is_empty() && !p.ty.is_empty();
        pieces
            .iter()
            .enumerate()
            .filter_map(|(at, p)| match (p.ty.is_empty(), named) {
                (true, true) => pieces[at..].iter().find(typed).map(|q| Named {
                    ty: q.ty.clone(),
                    ..p.clone()
                }),
                (true, false) => Some(Named::new("", &p.name)),
                (false, _) => Some(p.clone()),
            })
            .collect()
    }
}

/// A parameter, result or type parameter: its name, empty when it has none, and its type text.
#[derive(Clone)]
pub(crate) struct Named {
    /// The name.
    pub(crate) name: String,
    /// The type text as written, or the constraint of a type parameter.
    pub(crate) ty: String,
}

impl Named {
    /// An entry with the given name and type text.
    fn new(name: &str, ty: &str) -> Self {
        Self {
            name: name.to_string(),
            ty: ty.to_string(),
        }
    }

    /// One list piece: a name and a type, a lone identifier, which is either, or a type.
    fn piece(text: &str) -> Self {
        let keyword = |n: &str| matches!(n, "func" | "map" | "chan" | "struct" | "interface");
        let split = Code(text)
            .top_space()
            .map(|at| (&text[..at], text[at..].trim()))
            .filter(|(name, _)| Code(name).is_ident() && !keyword(name));
        match split {
            Some((name, ty)) => Self::new(name, ty),
            None if Code(text).is_ident() => Self::new(text, ""),
            None => Self::new("", text),
        }
    }
}

/// A function, a method or an interface method, with its types as written.
pub(crate) struct Func {
    /// The name.
    pub(crate) name: String,
    /// The receiver type of a method, such as `*Box[K, V]`.
    pub(crate) receiver: Option<String>,
    /// The type parameters it declares.
    pub(crate) tparams: Vec<Named>,
    /// The parameters; a variadic last one keeps its `...`.
    pub(crate) params: Vec<Named>,
    /// The results.
    pub(crate) results: Vec<Named>,
}

impl Func {
    /// The function a declaration such as `func (b *Box[K, V]) Get[T any](k K) (V, bool)`
    /// declares, or none when the text is not one that parses.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let text = collapse_whitespace(text);
        let rest = text.strip_prefix("func ")?;
        let (receiver, rest) = match rest.starts_with('(') {
            true => {
                let (inner, after) = Code(rest).group()?;
                (Some(Self::receiver(inner.trim())), after.trim_start())
            }
            false => (None, rest),
        };
        let name = Code(rest).ident();
        let tail = &rest[name.len()..];
        let (tparams, tail) = match tail.starts_with('[') {
            true => Code(tail)
                .group()
                .map(|(t, after)| (Code(t).params(), after))?,
            false => (vec![], tail),
        };
        Self::signature(name, tail, receiver, tparams)
    }

    /// The function type a function literal declares, read from `func(x int) string { ... }` as its
    /// signature without the body. None for any other text, and for a literal whose results name
    /// a struct or an interface, since their braces would end the type early.
    pub(crate) fn literal(value: &str) -> Option<Self> {
        let tail = value.trim().strip_prefix("func")?.trim_start();
        tail.starts_with('(').then_some(())?;
        let (_, after) = Code(tail).group()?;
        let end = Code(after).find_top("{").unwrap_or(after.len());
        let results = after[..end].trim();
        if results.contains("struct") || results.contains("interface") {
            return None;
        }
        Self::signature("", &tail[..tail.len() - after.len() + end], None, vec![])
    }

    /// The receiver type a receiver list names, without the receiver's name.
    fn receiver(inner: &str) -> String {
        match Code(inner).top_space() {
            Some(at) if Code(&inner[..at]).is_ident() => inner[at..].trim().to_string(),
            _ => inner.to_string(),
        }
    }

    /// The name and the rest of an interface line that declares a method, such as `M(x int)`.
    fn declared(line: &str) -> Option<(&str, &str)> {
        let name = Code(line).ident();
        let rest = &line[name.len()..];
        (!name.is_empty() && rest.starts_with('(')).then_some((name, rest))
    }

    /// The method an interface line declares, or none for any other line.
    fn member(line: &str) -> Option<Self> {
        let (name, rest) = Self::declared(line)?;
        Self::signature(name, rest, None, vec![])
    }

    /// The function read from the text that starts at its parameter list.
    fn signature(
        name: &str,
        text: &str,
        receiver: Option<String>,
        tparams: Vec<Named>,
    ) -> Option<Self> {
        let (params, results) = Code(text.trim()).group()?;
        let results = results.trim();
        let results = match results.starts_with('(') {
            true => Code(Code(results).group()?.0).params(),
            false if results.is_empty() => vec![],
            false => vec![Named::new("", results)],
        };
        Some(Self {
            name: name.to_string(),
            receiver,
            tparams,
            params: Code(params).params(),
            results,
        })
    }

    /// True when the last parameter is variadic.
    pub(crate) fn variadic(&self) -> bool {
        self.params.last().is_some_and(|p| p.ty.starts_with("..."))
    }

    /// The type parameters in scope: its own, then those its receiver names.
    pub(crate) fn scope(&self) -> Vec<String> {
        let receiver = self.receiver.as_deref().unwrap_or("");
        let args = receiver
            .find('[')
            .and_then(|at| Code(&receiver[at..]).group());
        let named = args.map(|(args, _)| Code(args).split(','));
        let names = named.into_iter().flatten();
        self.tparams
            .iter()
            .map(|p| p.name.clone())
            .chain(names.filter_map(|a| a.split_whitespace().next().map(String::from)))
            .collect()
    }
}

/// What a named type declares.
pub(crate) enum Shape {
    /// `type A = B`: the aliased type.
    Alias(String),
    /// `type A B`: the underlying type.
    Defined(String),
    /// A struct, with one line per field declaration.
    Struct(Vec<String>),
    /// An interface, with one line per member.
    Interface(Vec<String>),
}

/// The note pkg.go.dev writes in an interface that declares unexported methods, which its page
/// leaves out.
const UNEXPORTED_NOTE: &str = "contains filtered or unexported methods";

/// A named type: its name, its type parameters and its shape.
pub(crate) struct TypeDecl {
    /// The name.
    pub(crate) name: String,
    /// The type parameters, with their constraints.
    pub(crate) tparams: Vec<Named>,
    /// What it declares.
    pub(crate) shape: Shape,
    /// True for an interface that declares unexported methods, so no other package can implement
    /// it.
    pub(crate) sealed: bool,
}

impl TypeDecl {
    /// The named type a declaration such as `type Box[K comparable] struct { ... }` declares, or
    /// none when the text does not declare one that parses.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let rest = text.trim().strip_prefix("type ")?.trim_start();
        let name = Code(rest).ident();
        let rest = rest[name.len()..].trim_start();
        let generic = Code(rest).group().filter(|(inner, _)| {
            rest.starts_with('[')
                && !inner.trim().is_empty()
                && !inner.starts_with(|c: char| c.is_ascii_digit())
        });
        let (tparams, rest) = match generic {
            Some((inner, after)) => (Code(inner).params(), after.trim_start()),
            None => (vec![], rest),
        };
        let body = || {
            Code(&rest[rest.find('{')?..])
                .group()
                .map(|g| Code(g.0).lines())
        };
        let shape = match rest.strip_prefix("= ") {
            Some(aliased) => Shape::Alias(aliased.to_string()),
            None if rest.starts_with("struct") => Shape::Struct(body()?),
            None if rest.starts_with("interface") => Shape::Interface(body()?),
            None => Shape::Defined(rest.to_string()),
        };
        let sealed = matches!(shape, Shape::Interface(_)) && rest.contains(UNEXPORTED_NOTE);
        (!name.is_empty()).then(|| Self {
            name: name.to_string(),
            tparams,
            shape,
            sealed,
        })
    }

    /// The type a defined type, a struct or an interface is written over, with the members of a
    /// struct or interface joined by `; `. None for an alias, which is another name of its type.
    pub(crate) fn underlying(&self) -> Option<String> {
        match &self.shape {
            Shape::Alias(_) => None,
            Shape::Defined(text) => Some(text.clone()),
            Shape::Struct(lines) => Some(format!("struct{{{}}}", lines.join("; "))),
            Shape::Interface(lines) => Some(format!("interface{{{}}}", lines.join("; "))),
        }
    }

    /// The names of its type parameters.
    pub(crate) fn scope(&self) -> Vec<String> {
        self.tparams.iter().map(|p| p.name.clone()).collect()
    }

    /// The fields of a struct, in order.
    pub(crate) fn fields(&self) -> Vec<StructField> {
        match &self.shape {
            Shape::Struct(lines) => lines.iter().flat_map(|l| StructField::parse(l)).collect(),
            _ => vec![],
        }
    }

    /// The methods an interface declares, in order.
    pub(crate) fn methods(&self) -> Vec<Func> {
        match &self.shape {
            Shape::Interface(lines) => lines.iter().filter_map(|l| Func::member(l)).collect(),
            _ => vec![],
        }
    }

    /// The type-set lines of a constraint interface, such as `~int | ~string`, in order. Each
    /// line is a union of terms, which may be a single type such as `int`; the lines intersect.
    pub(crate) fn type_set(&self) -> Vec<String> {
        match &self.shape {
            Shape::Interface(lines) => lines
                .iter()
                .filter(|l| Func::declared(l).is_none() && Self::terms(l))
                .cloned()
                .collect(),
            _ => vec![],
        }
    }

    /// Whether an interface line lists type terms: a union, a `~` term, or one type that is not an
    /// interface, such as `int`, `[]byte` or `map[string]int`.
    fn terms(line: &str) -> bool {
        const TYPES: &str = "bool byte complex64 complex128 float32 float64 int int8 int16 int32 \
            int64 rune string uint uint8 uint16 uint32 uint64 uintptr";
        let literal = ["[", "*", "map[", "chan ", "<-chan ", "func(", "struct"];
        line.contains('|')
            || line.starts_with('~')
            || TYPES.split(' ').any(|name| name == line)
            || literal.iter().any(|prefix| line.starts_with(prefix))
    }

    /// The types it embeds: an interface's embedded types, or a struct's embedded fields. A
    /// union, a type term and a method are not embedded.
    pub(crate) fn embeds(&self) -> Vec<String> {
        let embedded = |l: &&String| Func::declared(l).is_none() && !Self::terms(l);
        match &self.shape {
            Shape::Struct(_) => {
                let fields = self.fields().into_iter().filter(|f| f.embedded);
                fields.map(|f| f.ty).collect()
            }
            Shape::Interface(lines) => lines.iter().filter(embedded).cloned().collect(),
            _ => vec![],
        }
    }
}

/// A struct field: its name, its type text, its tag and whether it is embedded.
pub(crate) struct StructField {
    /// The name; for an embedded field, the name of its type.
    pub(crate) name: String,
    /// The type text as written.
    pub(crate) ty: String,
    /// The tag with its backquotes, or empty.
    pub(crate) tag: String,
    /// True for an embedded field.
    pub(crate) embedded: bool,
}

impl StructField {
    /// The fields one struct line declares: names sharing a type, or one embedded type.
    fn parse(line: &str) -> Vec<Self> {
        let (decl, tag) = match line.find('`') {
            Some(at) => (line[..at].trim(), line[at..].trim()),
            None => (line.trim(), ""),
        };
        let field = |name: &str, embedded| Self {
            name: name.to_string(),
            ty: String::new(),
            tag: tag.to_string(),
            embedded,
        };
        match Code(decl).top_space() {
            None => {
                let bare = decl.trim_start_matches('*').split('[').next().unwrap_or("");
                let name = bare.rsplit('.').next().unwrap_or(bare);
                vec![Self {
                    ty: decl.to_string(),
                    ..field(name, true)
                }]
            }
            Some(_) => {
                let (names, ty) = Code(decl).names();
                let typed = |name: String| Self {
                    ty: ty.to_string(),
                    ..field(&name, false)
                };
                names.into_iter().map(typed).collect()
            }
        }
    }
}

/// One constant or variable: its kind, name, type text and value as written.
pub(crate) struct ValueDecl {
    /// `const` or `var`.
    pub(crate) kind: &'static str,
    /// The name.
    pub(crate) name: String,
    /// The type text, empty when the declaration names none.
    pub(crate) ty: String,
    /// The value after `=`, or empty.
    pub(crate) value: String,
}

impl ValueDecl {
    /// One value for each name a `const` or `var` declaration gives, in order; a group in
    /// parentheses is read one line at a time. Any other text gives none.
    pub(crate) fn parse(text: &str) -> Vec<Self> {
        let text = text.trim();
        let Some((kind, rest)) = ["const", "var"]
            .into_iter()
            .find_map(|kind| Some((kind, text.strip_prefix(kind)?.trim())))
        else {
            return vec![];
        };
        let lines = match rest.strip_prefix('(') {
            Some(group) => Code(group.trim_end().trim_end_matches(')')).lines(),
            None => vec![Code(rest).uncommented().to_string()],
        };
        let mut repeated = None;
        lines
            .iter()
            .filter(|line| !line.is_empty())
            .enumerate()
            .flat_map(|(index, line)| Self::line(kind, index, line, &mut repeated))
            .collect()
    }

    /// The values one line of a declaration gives. A constant spec without an expression repeats
    /// the type and expression of the last spec that had one, as Go does, and `iota` in the
    /// expression is replaced by the spec's index in its group. An integer expression is read as
    /// its value, and so is a concatenation of strings, since the compiler evaluates it: `2 * 3` and `6`
    /// are the same constant.
    fn line(
        kind: &'static str,
        index: usize,
        line: &str,
        repeated: &mut Option<(String, String)>,
    ) -> Vec<Self> {
        let (left, value) = line.split_once('=').unwrap_or((line, ""));
        let (names, ty) = Code(left.trim()).names();
        let (ty, value) = (ty.to_string(), value.trim().to_string());
        let (ty, value) = match (kind, value.is_empty(), repeated.clone()) {
            ("const", true, Some((repeated_ty, repeated_value))) => {
                (if ty.is_empty() { repeated_ty } else { ty }, repeated_value)
            }
            _ => (ty, value),
        };
        if kind == "const" && !value.is_empty() {
            *repeated = Some((ty.clone(), value.clone()));
        }
        let value = match kind {
            "const" => {
                let value = Self::with_iota(&value, index);
                fold::integer(&value)
                    .or_else(|| fold::string(&value))
                    .unwrap_or(value)
            }
            _ => value,
        };
        names
            .into_iter()
            .map(|name| Self {
                kind,
                name,
                ty: ty.clone(),
                value: value.clone(),
            })
            .collect()
    }

    /// The expression with each `iota` identifier replaced by the index of its spec in the group.
    fn with_iota(expr: &str, index: usize) -> String {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let (mut out, mut name) = (String::new(), String::new());
        for c in expr.chars().chain(Some(' ')) {
            if word(c) {
                name.push(c);
                continue;
            }
            match name.as_str() {
                "iota" => out.push_str(&index.to_string()),
                _ => out.push_str(&name),
            }
            name.clear();
            out.push(c);
        }
        out.pop();
        out
    }

    /// The type Go gives a variable that names none, as written: the default type of a value
    /// that is one literal (`int`, `float64`, `rune`, `string`, `bool`) or the type a composite
    /// literal names, with `&` becoming `*`. Empty when the value says neither, such as a call or
    /// an expression like `5 * time.Second`, whose type the page does not show.
    pub(crate) fn inferred(&self) -> String {
        let value = self.value.trim();
        let body = value.trim_start_matches(['-', '+']);
        let token = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
        let quoted = |q: char| {
            let inner = body.strip_prefix(q).and_then(|r| r.strip_suffix(q));
            let mut chars = inner.unwrap_or("\"").chars();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => _ = chars.next(),
                    c if c == q => return false,
                    _ => {}
                }
            }
            inner.is_some()
        };
        let number = body.starts_with(|c: char| c.is_ascii_digit() || c == '.')
            && body.chars().all(|c| token(c) || c == '+' || c == '-')
            && !body.ends_with('i');
        let hex = body.starts_with("0x") || body.starts_with("0X");
        let float = number
            && (body.contains('.')
                || (!hex && body.contains(['e', 'E']))
                || body.contains(['p', 'P']));
        match body {
            "true" | "false" if body == value => return "bool".into(),
            _ if number && float => return "float64".into(),
            _ if number && body.chars().all(token) => return "int".into(),
            _ if body.starts_with('"') && quoted('"') => return "string".into(),
            _ if body.starts_with('`')
                && body.ends_with('`')
                && body.len() > 1
                && !body[1..body.len() - 1].contains('`') =>
            {
                return "string".into();
            }
            _ if body.starts_with('\'') && quoted('\'') => return "rune".into(),
            _ => {}
        }
        let value = self.value.trim();
        let (pointer, body) = match value.strip_prefix('&') {
            Some(rest) => ("*", rest.trim_start()),
            None => ("", value),
        };
        let named = body.starts_with(|c: char| c.is_alphabetic() || c == '_' || c == '[');
        let Some(open) = Code(body).find_top("{").filter(|_| named) else {
            return String::new();
        };
        let ty = body[..open].trim();
        let literal = Code(body).close(open) == Some(body.len() - 1);
        let unknown = ty.contains("...")
            || ["struct", "func", "interface"]
                .iter()
                .any(|w| ty.starts_with(w));
        match literal && !unknown {
            true => format!("{pointer}{ty}"),
            false => String::new(),
        }
    }

    /// The untyped kind of the value's literal, or empty when it is not a literal.
    pub(crate) fn untyped(&self) -> &'static str {
        let v = self.value.trim_start_matches(['-', '+']).trim_start();
        let number = v.starts_with(|c: char| c.is_ascii_digit()) || v.starts_with(".5");
        match v {
            _ if v.starts_with(['"', '`']) => "untyped string",
            _ if v.starts_with('\'') => "untyped rune",
            "true" | "false" => "untyped bool",
            _ if number && v.contains('.') => "untyped float",
            _ if number => "untyped int",
            _ => "",
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "decl.test.rs"]
mod tests;
