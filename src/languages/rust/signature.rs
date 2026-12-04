//! Signature text: the bracket scanner, generic parameters, where-clauses, callables and their
//! parameters, the names a type resolves against, and the attribute, deprecation, impl header and
//! re-export readings of declaration text. Each reading takes a draft and returns it updated.

use super::model::{Draft, Extras, Receiver, SelfParam};
use super::page::{Names, Resolved};
use crate::base::html::collapse_whitespace;
use crate::model::{
    Deprecation, Kind, Origin, Param, ParamKind, Signature, Supertype, Symbol, TypeParam, TypeRef,
};
use std::ops::ControlFlow;

/// A rendered Rust signature as text, scanned at its top level: round, square and angle brackets
/// count, and a `>` that is the head of `->` closes nothing.
pub(crate) struct Text<'s>(pub(crate) &'s str);

/// The depth after the byte at `i`, given the depth before it: brackets open and close, and a `>`
/// that follows `-` is the head of an arrow.
fn byte_step(b: &[u8], depth: i32, i: usize) -> i32 {
    match b[i] {
        b'(' | b'[' | b'<' => depth + 1,
        b')' | b']' => depth - 1,
        b'>' if i == 0 || b[i - 1] != b'-' => depth - 1,
        _ => depth,
    }
}

/// The depth after a character, given the depth and the character before it.
fn char_step(depth: i32, prev: char, c: char) -> i32 {
    match c {
        '(' | '[' | '<' => depth + 1,
        ')' | ']' => depth - 1,
        '>' if prev != '-' => depth - 1,
        _ => depth,
    }
}

impl Text<'_> {
    /// Index of the bracket that closes the one at `open`.
    pub(crate) fn matching(&self, open: usize) -> Option<usize> {
        let b = self.0.as_bytes();
        (open..b.len())
            .try_fold(0, |depth, i| {
                let next = byte_step(b, depth, i);
                if next == 0 {
                    ControlFlow::Break(i)
                } else {
                    ControlFlow::Continue(next)
                }
            })
            .break_value()
    }

    /// Byte index of `pat` where no bracket is open.
    pub(crate) fn find_top(&self, pat: &str) -> Option<usize> {
        let b = self.0.as_bytes();
        (0..b.len())
            .try_fold(0, |depth, i| {
                let next = byte_step(b, depth, i);
                if next == 0 && self.0[i..].starts_with(pat) {
                    ControlFlow::Break(i)
                } else {
                    ControlFlow::Continue(next)
                }
            })
            .break_value()
    }

    /// Splits at `sep` where no bracket is open; the trimmed, non-empty pieces.
    pub(crate) fn split_top(&self, sep: char) -> Vec<String> {
        let (pieces, last, _, _) = self.0.chars().fold(
            (Vec::<String>::new(), String::new(), 0, ' '),
            |(pieces, cur, depth, prev), c| {
                let depth = char_step(depth, prev, c);
                if c == sep && depth == 0 {
                    let pieces = pieces.into_iter().chain([cur.trim().to_string()]).collect();
                    (pieces, String::new(), depth, c)
                } else {
                    (pieces, format!("{cur}{c}"), depth, c)
                }
            },
        );
        pieces
            .into_iter()
            .chain([last.trim().to_string()])
            .filter(|x| !x.is_empty())
            .collect()
    }

    /// `pat: Type` split at the first single colon that no bracket encloses.
    pub(crate) fn split_colon(&self) -> Option<(String, String)> {
        let b = self.0.as_bytes();
        let at = (0..b.len())
            .try_fold(0, |depth, i| {
                let single = b[i] == b':'
                    && depth == 0
                    && b.get(i + 1) != Some(&b':')
                    && (i == 0 || b[i - 1] != b':');
                if single {
                    ControlFlow::Break(i)
                } else {
                    ControlFlow::Continue(byte_step(b, depth, i))
                }
            })
            .break_value()?;
        Some((
            self.0[..at].trim().to_string(),
            self.0[at + 1..].trim().to_string(),
        ))
    }

    /// The leading identifier.
    pub(crate) fn ident(&self) -> String {
        self.0
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect()
    }

    /// The leading path (`a::b::C`).
    pub(crate) fn ident_path(&self) -> String {
        self.0
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
            .collect()
    }
}

impl<'s> Text<'s> {
    /// The text without the reference, pointer and qualifier words in front of its head type.
    pub(crate) fn unqualified(&self) -> &'s str {
        unqualify(self.0)
    }

    /// The generic arguments (`Option<Box<T>>` gives `Box<T>`), lifetimes dropped. A tuple gives
    /// its elements and an array its element type.
    pub(crate) fn generic_args(&self) -> Vec<String> {
        let s = self.unqualified();
        let (open, array) = if s.starts_with('(') {
            (0, false)
        } else if s.starts_with('[') {
            (0, true)
        } else {
            let n = Text(s).ident_path().len();
            if !s[n..].starts_with('<') {
                return vec![];
            }
            (n, false)
        };
        let Some(close) = Text(s).matching(open) else {
            return vec![];
        };
        let inner = &s[open + 1..close];
        let parts: Vec<String> = if array {
            Text(inner).split_top(';').into_iter().take(1).collect()
        } else {
            Text(inner).split_top(',')
        };
        parts.into_iter().filter(|p| !p.starts_with('\'')).collect()
    }
}

/// Drops the reference, pointer, lifetime and qualifier words in front of a type, repeatedly.
fn unqualify(t: &str) -> &str {
    let trimmed = t.trim_start();
    let stripped = if let Some(r) = trimmed
        .strip_prefix('&')
        .or_else(|| trimmed.strip_prefix('*'))
    {
        r
    } else if trimmed.starts_with('\'') {
        trimmed.split_once(' ').map_or("", |x| x.1)
    } else {
        trimmed
    };
    let next = ["mut ", "dyn ", "impl ", "const ", "unsafe "]
        .iter()
        .find_map(|kw| stripped.strip_prefix(*kw))
        .unwrap_or(stripped);
    if next == t { next } else { unqualify(next) }
}

/// The names a type resolves against: the crate, the page's links, the generic parameters in
/// scope and the enclosing type.
#[derive(Clone)]
pub(crate) struct Scope<'a> {
    /// The crate the page belongs to.
    pub(crate) krate: &'a str,
    /// The links of the page.
    pub(crate) names: &'a Names,
    /// Generic parameters in scope (type, lifetime and const names).
    pub(crate) params: Vec<String>,
    /// The id of the type whose `Self` this scope names.
    pub(crate) self_id: Option<String>,
}

impl<'a> Scope<'a> {
    /// The scope of a page with no generic parameters in scope.
    pub(crate) fn new(krate: &'a str, names: &'a Names) -> Self {
        Self {
            krate,
            names,
            params: vec![],
            self_id: None,
        }
    }

    /// This scope with the given generic parameter names added.
    pub(crate) fn with(&self, extra: &[String]) -> Scope<'a> {
        Scope {
            params: self.params.iter().chain(extra).cloned().collect(),
            ..self.clone()
        }
    }

    /// This scope with `Self` naming the type with the given id.
    pub(crate) fn with_self(&self, id: &str) -> Scope<'a> {
        Scope {
            self_id: Some(id.to_string()),
            ..self.clone()
        }
    }
}

impl Scope<'_> {
    /// The type as a [`TypeRef`]: its origin and target from the page's links, the generic
    /// parameters in scope or the primitive names, and its generic arguments read recursively.
    pub(crate) fn type_ref(&self, text: &str) -> TypeRef {
        let t = collapse_whitespace(text);
        let (origin, target) = self.resolve(&t);
        let args = Text(&t)
            .generic_args()
            .iter()
            .map(|a| self.type_ref(a))
            .collect();
        TypeRef {
            text: t,
            origin,
            target,
            args,
            nullable: None,
        }
    }

    /// The origin and target of a type's head.
    fn resolve(&self, t: &str) -> (Origin, Option<String>) {
        let s = Text(t).unqualified();
        if s.starts_with(['(', '[', '!']) || s.starts_with("fn(") || s.starts_with("fn ") {
            return (Origin::Builtin, None);
        }
        let name = Text(s).ident_path();
        if name.is_empty() {
            return (Origin::Unknown, None);
        }
        if name == "Self" {
            return (Origin::Internal, self.self_id.clone());
        }
        if name.contains("::") {
            let Resolved { origin, target } = Resolved::of_path(&name, self.krate);
            return (origin, target);
        }
        if self.params.iter().any(|p| *p == name) {
            return (Origin::TypeParam, None);
        }
        if PRIMITIVES.contains(&name.as_str()) {
            return (Origin::Builtin, None);
        }
        match self.names.get(&name) {
            Some(r) => (r.origin, r.target.clone()),
            None => (Origin::Unknown, None),
        }
    }
}

/// The primitive type names a type resolves to without a link.
const PRIMITIVES: &[&str] = &[
    "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16",
    "u32", "u64", "u128", "usize", "never",
];

/// One declared generic parameter of an item, method or impl: its name, bounds and default.
pub(crate) struct Generic {
    /// The parameter's name, lifetimes with their leading `'`.
    pub(crate) name: String,
    /// The bounds written after the colon.
    pub(crate) bounds: Vec<String>,
    /// The default written after `=`.
    pub(crate) default: Option<String>,
    /// The type of a const parameter.
    pub(crate) konst: Option<String>,
}

impl Generic {
    /// The names of the parameters, in order.
    pub(crate) fn names(gens: &[Generic]) -> Vec<String> {
        gens.iter().map(|g| g.name.clone()).collect()
    }

    /// The parameters written between `<` and `>`, in order.
    pub(crate) fn list(inner: &str) -> Vec<Generic> {
        Text(inner)
            .split_top(',')
            .iter()
            .map(|p| Self::parse(p))
            .collect()
    }

    /// Reads one parameter: `const N: usize = 3`, a lifetime, or `T: Bound = Default`.
    fn parse(p: &str) -> Generic {
        if let Some(rest) = p.strip_prefix("const ") {
            let (name, ty) = Text(rest)
                .split_colon()
                .unwrap_or_else(|| (rest.trim().to_string(), String::new()));
            let ty = ty.split(" = ").next().unwrap_or("").to_string();
            return Generic {
                name,
                bounds: vec![],
                default: None,
                konst: Some(ty),
            };
        }
        if p.starts_with('\'') {
            let name = p
                .split(|c: char| c == ':' || c.is_whitespace())
                .next()
                .unwrap_or("")
                .to_string();
            return Generic {
                name,
                bounds: vec![],
                default: None,
                konst: None,
            };
        }
        let (head, default) = match Text(p).find_top(" = ") {
            Some(i) => (p[..i].to_string(), Some(p[i + 3..].trim().to_string())),
            None => (p.to_string(), None),
        };
        let (name, bounds) = match Text(&head).split_colon() {
            Some((n, b)) => (n, Text(&b).split_top('+')),
            None => (head.trim().to_string(), vec![]),
        };
        Generic {
            name,
            bounds,
            default,
            konst: None,
        }
    }

    /// The `<...>` after an item name, and what follows it.
    pub(crate) fn leading(s: &str) -> (Vec<Generic>, &str) {
        let s = s.trim_start();
        if !s.starts_with('<') {
            return (vec![], s);
        }
        match Text(s).matching(0) {
            Some(close) => (Self::list(&s[1..close]), &s[close + 1..]),
            None => (vec![], s),
        }
    }
}

/// The text of a where-clause, with or without its `where` keyword.
pub(crate) struct WhereClause(pub(crate) String);

impl WhereClause {
    /// Each predicate of the clause: its left side and its `+`-separated bounds, in order.
    pub(crate) fn pairs(&self) -> Vec<(String, Vec<String>)> {
        let t = self.0.trim();
        let body = t.strip_prefix("where").unwrap_or(t);
        Text(body)
            .split_top(',')
            .iter()
            .filter_map(|p| {
                let (lhs, rhs) = Text(p).split_colon()?;
                Some((lhs, Text(&rhs).split_top('+')))
            })
            .collect()
    }
}

/// The generics of one declaration: its parameters and its where-clause.
pub(crate) struct Declared {
    /// The parameters, in declaration order.
    pub(crate) gens: Vec<Generic>,
    /// The where-clause that bounds them.
    pub(crate) wheres: WhereClause,
}

impl Declared {
    /// Adds the parameters to the draft. A where-clause bound on a declared parameter merges into
    /// its bounds; every other predicate and each const parameter's type go to the extras.
    pub(crate) fn apply(&self, draft: Draft, sc: &Scope<'_>) -> Draft {
        let consts = self
            .gens
            .iter()
            .filter_map(|g| g.konst.clone().map(|ty| (g.name.clone(), ty)))
            .collect();
        let params: Vec<TypeParam> = self
            .gens
            .iter()
            .map(|g| TypeParam {
                name: g.name.clone(),
                bounds: g.bounds.iter().map(|b| sc.type_ref(b)).collect(),
                variance: None,
                default: g.default.as_deref().map(|d| sc.type_ref(d)),
            })
            .collect();
        let (params, rest) = self.wheres.pairs().into_iter().fold(
            (params, vec![]),
            |(params, rest): (Vec<TypeParam>, Vec<String>), (lhs, bounds)| match params
                .iter()
                .position(|t| t.name == lhs)
            {
                Some(i) => (merge_bounds(params, i, &bounds, sc), rest),
                None => (
                    params,
                    rest.into_iter()
                        .chain([format!("{lhs}: {}", bounds.join(" + "))])
                        .collect(),
                ),
            },
        );
        Draft {
            symbol: Symbol {
                type_params: params,
                ..draft.symbol
            },
            extras: Extras {
                const_params: consts,
                where_rest: rest,
                ..draft.extras
            },
        }
    }
}

/// The type parameters with the bounds added to the one at `index`, each bound once.
fn merge_bounds(
    params: Vec<TypeParam>,
    index: usize,
    bounds: &[String],
    sc: &Scope<'_>,
) -> Vec<TypeParam> {
    params
        .into_iter()
        .enumerate()
        .map(|(j, tp)| {
            if j != index {
                return tp;
            }
            let merged = bounds.iter().fold(tp.bounds, |acc, b| {
                let r = sc.type_ref(b);
                if acc.iter().any(|x| x.text == r.text) {
                    acc
                } else {
                    acc.into_iter().chain([r]).collect()
                }
            });
            TypeParam {
                bounds: merged,
                ..tp
            }
        })
        .collect()
}

/// A function declaration or a method heading, with its modifiers, generics, parameters and return
/// type read out of the declaration text.
pub(crate) struct Callable {
    /// The modifier words the heading carries (`const`, `async`, `unsafe`, `extern "abi"`, ...).
    pub(crate) modifiers: Vec<String>,
    /// The function's name.
    pub(crate) name: String,
    /// The generic parameters.
    pub(crate) generics: Vec<Generic>,
    /// The parameters as written.
    pub(crate) params: ParamList,
    /// The return type as written, if any.
    pub(crate) ret: Option<String>,
}

impl Callable {
    /// Reads a declaration such as `pub unsafe extern "C" fn name<T>(a: T) -> u8`; none when the
    /// text is not one.
    pub(crate) fn parse(decl: &str) -> Option<Self> {
        let t = collapse_whitespace(decl);
        let (head, rest) = match t.strip_prefix("fn ") {
            Some(r) => ("", r),
            None => t.split_once(" fn ")?,
        };
        let words: Vec<&str> = head.split_whitespace().collect();
        let name_len = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let name = rest[..name_len].to_string();
        let (generics, after) = Generic::leading(&rest[name_len..]);
        let after = after.trim_start();
        if !after.starts_with('(') {
            return None;
        }
        let close = Text(after).matching(0)?;
        let params = ParamList(Text(&after[1..close]).split_top(','));
        let tail = after[close + 1..].trim_start();
        let ret = tail
            .strip_prefix("->")
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty());
        Some(Self {
            modifiers: modifiers_of(&words),
            name,
            generics,
            params,
            ret,
        })
    }

    /// Writes the signature into the draft: the kind (`Method` with a receiver, else `Function`),
    /// the signature, the modifiers and the receiver.
    pub(crate) fn apply(&self, draft: Draft, sc: &Scope<'_>) -> Draft {
        let (receiver, params) = self.params.lower(sc);
        let kind = if receiver.is_some() {
            Kind::Method
        } else {
            Kind::Function
        };
        Draft {
            symbol: Symbol {
                kind,
                signature: Some(Signature {
                    params,
                    returns: self.ret.as_deref().map(|r| sc.type_ref(r)),
                    throws: vec![],
                }),
                modifiers: draft
                    .symbol
                    .modifiers
                    .into_iter()
                    .chain(self.modifiers.iter().cloned())
                    .collect(),
                ..draft.symbol
            },
            extras: Extras {
                self_param: receiver,
                ..draft.extras
            },
        }
    }
}

/// The modifier words of a heading, in order. `extern` takes the word after it as its ABI, `"C"`
/// when there is none.
fn modifiers_of(words: &[&str]) -> Vec<String> {
    match words {
        [] => vec![],
        [w @ ("const" | "async" | "unsafe" | "default"), rest @ ..] => {
            std::iter::once(w.to_string())
                .chain(modifiers_of(rest))
                .collect()
        }
        ["extern", abi, rest @ ..] => std::iter::once(format!("extern {abi}"))
            .chain(modifiers_of(rest))
            .collect(),
        ["extern"] => vec!["extern \"C\"".to_string()],
        [_, rest @ ..] => modifiers_of(rest),
    }
}

/// The parameter list of a callable as its texts, lowered into model parameters.
pub(crate) struct ParamList(pub(crate) Vec<String>);

impl ParamList {
    /// The receiver, if the list has one (the last one written), and the other parameters in
    /// order.
    pub(crate) fn lower(&self, sc: &Scope<'_>) -> (Option<SelfParam>, Vec<Param>) {
        let receiver = self
            .0
            .iter()
            .filter_map(|p| {
                Receiver::of(p).map(|kind| SelfParam {
                    kind,
                    text: p.clone(),
                })
            })
            .last();
        let params = self
            .0
            .iter()
            .filter(|p| Receiver::of(p).is_none())
            .map(|p| lower_param(p, sc))
            .collect();
        (receiver, params)
    }
}

/// One parameter as written: the variadic `...`, or a `name: Type` (or bare name) parameter.
fn lower_param(p: &str, sc: &Scope<'_>) -> Param {
    if p == "..." {
        return Param {
            name: "...".into(),
            kind: ParamKind::Variadic,
            ty: None,
            optional: false,
            default: None,
        };
    }
    let (name, ty) = Text(p)
        .split_colon()
        .unwrap_or_else(|| (p.to_string(), String::new()));
    Param {
        name: name.trim_start_matches("mut ").to_string(),
        kind: ParamKind::Positional,
        ty: (!ty.is_empty()).then(|| sc.type_ref(&ty)),
        optional: false,
        default: None,
    }
}

impl Receiver {
    /// The receiver kind a parameter spells, if it is a receiver at all.
    pub(crate) fn of(param: &str) -> Option<Self> {
        let words: Vec<String> = param
            .split_whitespace()
            .map(|w| {
                if w.starts_with("&'") {
                    "&".to_string()
                } else {
                    w.to_string()
                }
            })
            .collect();
        let s = words.join(" ");
        match s.as_str() {
            "self" | "mut self" => Some(Self::Value),
            "&self" | "& self" => Some(Self::Ref),
            "&mut self" | "& mut self" => Some(Self::RefMut),
            _ if s.starts_with("self:") || s.starts_with("mut self:") => Some(Self::Typed),
            _ => None,
        }
    }
}

/// The supertraits of a trait: the `: A + B` list after its name and the `Self:` bounds of its
/// where-clause. Rustdoc renders both, so either spelling gives the same `extends` entries.
pub(crate) struct Supertraits<'s> {
    /// The declaration's text after the trait's name and generics.
    pub(crate) after: &'s str,
    /// The trait's where-clause.
    pub(crate) wheres: &'s WhereClause,
}

impl Supertraits<'_> {
    /// The supertypes with each supertrait not already listed appended, in order.
    pub(crate) fn read(&self, sc: &Scope<'_>, out: Vec<Supertype>) -> Vec<Supertype> {
        let listed = match self.after.strip_prefix(':') {
            Some(body) => Text(body.split('{').next().unwrap_or("")).split_top('+'),
            None => vec![],
        };
        let self_bounds = self
            .wheres
            .pairs()
            .into_iter()
            .filter(|(lhs, _)| lhs == "Self")
            .flat_map(|(_, bounds)| bounds);
        let texts: Vec<String> = listed.into_iter().chain(self_bounds).collect();
        texts
            .iter()
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
            .fold(out, |acc, t| {
                let ty = sc.type_ref(t);
                if acc.iter().any(|s| s.ty.text == ty.text) {
                    acc
                } else {
                    acc.into_iter()
                        .chain([Supertype {
                            relation: "extends".into(),
                            ty,
                        }])
                        .collect()
                }
            })
    }
}

/// The `Trait for Type` header of an impl block, with the block's generic parameters.
pub(crate) struct ImplHeader {
    /// The generic parameters between `impl<` and `>`, as written.
    pub(crate) generics: String,
    /// The rest of the header: `Trait for Type`, or the type alone.
    pub(crate) rest: String,
}

impl ImplHeader {
    /// `impl<T> Clone for Pt<T>` gives the generics `T` and the rest `Clone for Pt<T>`.
    pub(crate) fn parse(t: &str) -> Self {
        let s = t
            .trim()
            .strip_prefix("impl")
            .unwrap_or(t.trim())
            .trim_start();
        if s.starts_with('<')
            && let Some(close) = Text(s).matching(0)
        {
            return Self {
                generics: s[1..close].to_string(),
                rest: s[close + 1..].trim().to_string(),
            };
        }
        Self {
            generics: String::new(),
            rest: s.to_string(),
        }
    }
}

/// One re-export listed on a module page: `pub use path::Item as Alias;` (globs are not listed).
pub(crate) struct Reexport {
    /// The source path as written.
    pub(crate) src: String,
    /// The alias the item is exported under, if any.
    pub(crate) alias: Option<String>,
}

impl Reexport {
    /// Reads the text of a re-export entry; none for a glob (`*`).
    pub(crate) fn parse(spec: &str) -> Option<Self> {
        let spec = spec
            .trim_start_matches("pub ")
            .trim_start_matches("use ")
            .trim_end_matches(';')
            .trim();
        if spec.ends_with('*') {
            return None;
        }
        let (src, alias) = match spec.split_once(" as ") {
            Some((s, a)) => (s.trim().to_string(), Some(a.trim().to_string())),
            None => (spec.to_string(), None),
        };
        Some(Self { src, alias })
    }

    /// The name the module exports the item under: the alias, else the source's last segment.
    pub(crate) fn export_name(&self) -> String {
        match &self.alias {
            Some(a) => a.clone(),
            None => self
                .src
                .rsplit("::")
                .next()
                .unwrap_or(&self.src)
                .to_string(),
        }
    }
}

/// An attribute line of an item declaration, such as `#[non_exhaustive]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Attribute {
    /// `#[non_exhaustive]`.
    NonExhaustive,
    /// Any other attribute, as the text between `#[` and `]`.
    Other(String),
}

impl Attribute {
    /// The attribute named by the text between `#[` and `]`.
    pub(crate) fn parse(text: &str) -> Self {
        match text {
            "non_exhaustive" => Self::NonExhaustive,
            _ => Self::Other(text.to_string()),
        }
    }

    /// True for `#[non_exhaustive]`.
    pub(crate) fn is_non_exhaustive(&self) -> bool {
        *self == Self::NonExhaustive
    }

    /// The text between `#[` and `]`.
    pub(crate) fn text(&self) -> String {
        match self {
            Self::NonExhaustive => "non_exhaustive".into(),
            Self::Other(t) => t.clone(),
        }
    }
}

/// Reads a stability badge's text into a deprecation: `Deprecated since 1.2.0: use x` or
/// `Deprecated: x`.
pub(crate) fn deprecation(badge: &str) -> Deprecation {
    let non_empty = |s: &str| {
        let t = s.trim();
        (!t.is_empty()).then(|| t.to_string())
    };
    let rest = badge.trim_start_matches("Deprecated").trim_start();
    let (since, message) = match rest.strip_prefix("since ") {
        Some(r) => match r.split_once(':') {
            Some((s, m)) => (Some(s.trim().to_string()), non_empty(m)),
            None => (Some(r.trim().to_string()), None),
        },
        None => (None, non_empty(rest.strip_prefix(':').unwrap_or(""))),
    };
    Deprecation {
        message,
        since,
        for_removal: false,
    }
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
