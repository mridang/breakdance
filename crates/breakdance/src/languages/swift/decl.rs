//! The declaration of a symbol, as its tokens and the text they spell: the introducer and the
//! modifiers before it, the attributes, the generic parameters and the `where` clause, a
//! callable's parameters and tail, and the type or value a property, alias or case writes.

use super::model::Token;
use super::types::Types;
use crate::base::html::collapse_whitespace;
use crate::model::{Param, ParamKind, TypeParam, TypeRef};
use serde_json::{Value, json};
use std::iter::repeat_n;
use std::ops::ControlFlow::{Break, Continue};

/// The attributes that do not change how a caller uses a declaration: availability, Objective-C
/// and linkage hints, inlining and attributes that only guide the compiler.
const COMPILER_ATTRIBUTES: &[&str] = &[
    "available",
    "backDeployed",
    "discardableResult",
    "dynamicCallable",
    "dynamicMemberLookup",
    "exclusivity",
    "frozen",
    "implementation",
    "inline",
    "inlinable",
    "main",
    "NSApplicationMain",
    "nonobjc",
    "objc",
    "objcMembers",
    "preconcurrency",
    "retroactive",
    "testable",
    "UIApplicationMain",
    "unsafe",
    "usableFromInline",
    "warn_unqualified_access",
];

/// A declaration: the kind of the symbol it declares and its tokens.
pub(crate) struct Decl<'a> {
    /// The `swift.*` kind of the symbol.
    kind: &'static str,
    /// The tokens, in order.
    tokens: Vec<Token<'a>>,
    /// The text the tokens spell.
    text: String,
}

impl<'a> Decl<'a> {
    /// The declaration of a symbol of `kind` that the tokens spell.
    pub(crate) fn new(kind: &'static str, tokens: Vec<Token<'a>>) -> Self {
        let text = tokens.iter().map(|t| t.spelling).collect();
        Self { kind, tokens, text }
    }

    /// The text the tokens spell.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// The tokens as declaration fragments of the symbol-graph format.
    pub(crate) fn fragments(&self) -> Vec<Value> {
        self.tokens.iter().map(|t| t.json()).collect()
    }

    /// The spellings of the tokens of one kind, in order.
    fn spellings(&self, kind: &str) -> Vec<&'a str> {
        let tokens = self.tokens.iter().filter(|t| t.kind == kind);
        tokens.map(|t| t.spelling).collect()
    }

    /// The attributes the declaration writes, such as `@discardableResult`.
    pub(crate) fn annotations(&self) -> Vec<String> {
        Self::attribute_names(&self.tokens)
    }

    /// The attributes the tokens write, each whole. DocC writes `@MainActor` as an `@` token and a
    /// `MainActor` token, both of the attribute kind, and `@escaping` as one token.
    fn attribute_names(tokens: &[Token<'_>]) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        let mut open = false;
        for token in tokens {
            if token.kind != "attribute" {
                open = false;
                continue;
            }
            match (open, token.spelling.trim()) {
                (_, "@") => {
                    names.push("@".into());
                    open = true;
                }
                (true, name) => {
                    if let Some(last) = names.last_mut() {
                        last.push_str(name);
                    }
                    open = false;
                }
                (false, name) => names.push(name.into()),
            }
        }
        names
    }

    /// The attributes written before the introducer that a caller can see: `@MainActor`, or the
    /// property wrapper of a property. An attribute that only guides the compiler or the linker,
    /// such as `@available` or `@inlinable`, is left out, and so is one with a leading underscore.
    pub(crate) fn leading_attributes(&self) -> Vec<String> {
        let before = &self.tokens[..self.intro().unwrap_or(0)];
        let names = Self::attribute_names(before).into_iter().filter(|name| {
            let bare = name.trim_start_matches('@');
            !name.starts_with("@_") && !COMPILER_ATTRIBUTES.contains(&bare)
        });
        let mut seen: Vec<String> = Vec::new();
        for name in names {
            if !seen.contains(&name) {
                seen.push(name);
            }
        }
        seen
    }

    /// The index of the keyword that introduces the declaration, when one of its kind is there.
    fn intro(&self) -> Option<usize> {
        let words: &[&str] = match self.kind {
            "swift.struct" => &["struct"],
            "swift.class" => &["class", "actor"],
            "swift.enum" => &["enum"],
            "swift.protocol" => &["protocol"],
            "swift.typealias" => &["typealias"],
            "swift.enum.case" => &["case"],
            "swift.init" => &["init"],
            "swift.method" | "swift.type.method" | "swift.func" | "swift.func.op" => &["func"],
            "swift.property" | "swift.type.property" | "swift.var" => &["var", "let"],
            "swift.subscript" | "swift.type.subscript" => &["subscript"],
            "swift.associatedtype" => &["associatedtype"],
            "swift.macro" => &["macro"],
            _ => &[],
        };
        let keyword = |t: &Token| t.kind == "keyword" && words.contains(&t.spelling);
        self.tokens.iter().position(keyword)
    }

    /// The keyword that introduces the declaration.
    pub(crate) fn introducer(&self) -> Option<&'a str> {
        self.intro().map(|at| self.tokens[at].spelling)
    }

    /// The byte offset in the text right after the introducer.
    fn after_intro(&self) -> Option<usize> {
        let spelled = |at: usize| self.tokens[..=at].iter().map(|t| t.spelling.len()).sum();
        self.intro().map(spelled)
    }

    /// The text after the introducer.
    fn rest(&self) -> Option<&str> {
        self.after_intro().map(|at| &self.text[at..])
    }

    /// The keywords before the introducer, then an `actor` or `let` introducer, then an implied
    /// `static` for a type member that writes neither `static` nor `class`.
    pub(crate) fn modifiers(&self) -> Vec<String> {
        let before = self.tokens[..self.intro().unwrap_or(0)].iter();
        let introducer = self.introducer().filter(|w| matches!(*w, "actor" | "let"));
        let words: Vec<&str> = before
            .filter(|t| t.kind == "keyword")
            .map(|t| t.spelling)
            .chain(introducer)
            .collect();
        let implied =
            self.kind.contains(".type.") && !words.iter().any(|w| matches!(*w, "static" | "class"));
        let implied = implied.then_some("static");
        words.into_iter().chain(implied).map(String::from).collect()
    }

    /// The generic parameter names the declaration writes, each once, in order.
    pub(crate) fn generic_names(&self) -> Vec<&'a str> {
        let all = self.spellings("genericParameter");
        let first = |(at, name): &(usize, &&str)| !all[..*at].contains(name);
        all.iter()
            .enumerate()
            .filter(first)
            .map(|(_, n)| *n)
            .collect()
    }

    /// The requirements of the `where` clause, which DocC writes in full (`T : Hashable`).
    fn constraints(&self) -> Vec<Constraint<'_>> {
        let clause = self.text.split_once(" where ").map(|(_, clause)| clause);
        let parts = clause.into_iter().flat_map(|c| c.split(", "));
        parts.filter_map(Constraint::parse).collect()
    }

    /// The generic parameters and the constraints as the symbol-graph format writes them, or
    /// none when the declaration has neither.
    pub(crate) fn generics(&self) -> Option<Value> {
        let (names, constraints) = (self.generic_names(), self.constraints());
        let params: Vec<Value> = names
            .iter()
            .enumerate()
            .map(|(index, name)| json!({"name": name, "index": index, "depth": 0}))
            .collect();
        let constraints: Vec<Value> = constraints.iter().map(Constraint::json).collect();
        (!params.is_empty() || !constraints.is_empty())
            .then(|| json!({"parameters": params, "constraints": constraints}))
    }

    /// The generic parameters, each with the conformances the `where` clause writes on it.
    pub(crate) fn type_params(&self, types: &Types) -> Vec<TypeParam> {
        let constraints = self.constraints();
        let bounds = |name: &str| {
            let on = constraints.iter().filter(|c| c.lhs == name && c.is_bound());
            on.map(|c| types.parse(c.rhs)).collect()
        };
        self.generic_names()
            .into_iter()
            .map(|name| TypeParam {
                name: name.into(),
                bounds: bounds(name),
                variance: None,
                default: None,
            })
            .collect()
    }

    /// The constraints that are not a conformance of one of the declaration's own parameters.
    pub(crate) fn other_constraints(&self) -> Vec<Value> {
        let names = self.generic_names();
        let other = self.constraints().into_iter();
        let other = other.filter(|c| !(names.contains(&c.lhs) && c.is_bound()));
        other.map(|c| c.json()).collect()
    }

    /// The `where` clause, everything after the first ` where `.
    pub(crate) fn where_clause(&self) -> Option<String> {
        let at = self.text.find(" where ")?;
        Some(collapse_whitespace(&self.text[at + 7..]))
    }

    /// The parameters and tail of a callable, or none for a kind that takes no parameters, one
    /// with no introducer, or one whose parameter list does not close. A callable with no
    /// parameter list has neither.
    pub(crate) fn callable(&self, types: &Types) -> Option<Callable> {
        let callable = matches!(
            self.kind,
            "swift.method"
                | "swift.type.method"
                | "swift.func"
                | "swift.func.op"
                | "swift.init"
                | "swift.subscript"
                | "swift.type.subscript"
                | "swift.enum.case"
                | "swift.macro"
        );
        let start = self.after_intro().filter(|_| callable)?;
        let Some(open) = self.open(start) else {
            return Some(Callable::default());
        };
        let close = Types::BRACKETS.matching_close(&self.text, open)?;
        let chunks = Types::BRACKETS.split_trimmed(&self.text[open + 1..close], ',', true);
        let (params, labels) = chunks
            .iter()
            .enumerate()
            .filter(|(_, chunk)| !chunk.is_empty())
            .map(|(at, chunk)| Callable::param(chunk, at, types))
            .unzip();
        Some(Callable {
            params,
            labels,
            ..Callable::tail(self.text[close + 1..].trim(), types)
        })
    }

    /// The byte offset of the `(` that opens the parameter list, after `start`. Only plain-text
    /// tokens count, so an operator's name is not taken for a bracket.
    fn open(&self, start: usize) -> Option<usize> {
        let plain: Vec<bool> = (self.tokens.iter())
            .flat_map(|t| repeat_n(t.kind == "text", t.spelling.len()))
            .collect();
        let chars = self.text[start..].char_indices();
        let scan = chars.map(|(at, c)| (start + at, c)).try_fold(
            (0, None),
            |(depth, prev), (at, c)| match (plain.get(at) == Some(&true), c) {
                (true, '(') if depth == 0 => Break(at),
                (true, '<') => Continue((depth + 1, Some(c))),
                (true, '>') if prev != Some('-') => Continue((depth - 1, Some(c))),
                _ => Continue((depth, Some(c))),
            },
        );
        scan.break_value()
    }

    /// The `?` or `!` that makes an initializer failable.
    pub(crate) fn failable(&self) -> Option<char> {
        let first = self.rest()?.trim_start().chars().next();
        first.filter(|c| matches!(c, '?' | '!'))
    }

    /// The accessors a property or variable writes in its `{ ... }` block, such as `get` and `set`.
    /// A stored property writes none.
    fn accessors(&self) -> Vec<&str> {
        let rest = self.rest().unwrap_or("");
        let block = Types::BRACKETS
            .find_top(rest, " {")
            .map(|at| rest[at + 2..].trim().trim_end_matches('}'));
        let words = block
            .into_iter()
            .flat_map(|b| b.split(|c: char| !c.is_alphanumeric()));
        words.filter(|w| !w.is_empty()).collect()
    }

    /// Whether a property or variable writes an accessor block that has a getter and no setter,
    /// such as `var count: Int { get }`.
    pub(crate) fn is_get_only(&self) -> bool {
        let accessors = self.accessors();
        accessors.contains(&"get") && !accessors.contains(&"set")
    }

    /// The types an associated type must conform to or inherit from: the comma-separated list after
    /// its `:`, without a default or a `where` clause.
    pub(crate) fn associated_bounds(&self) -> Vec<String> {
        let rest = self.rest().unwrap_or("");
        let Some(at) = Types::BRACKETS.find_top(rest, " : ") else {
            return Vec::new();
        };
        let bounds = rest[at + 3..].split(" where ").next().unwrap_or("");
        let bounds = Types::BRACKETS
            .find_top(bounds, " = ")
            .map_or(bounds, |e| &bounds[..e]);
        let parts = Types::BRACKETS.split_trimmed(bounds, ',', true);
        parts
            .iter()
            .map(|b| collapse_whitespace(b))
            .filter(|b| !b.is_empty())
            .collect()
    }

    /// Whether a protocol lists `AnyObject`, or the older `class`, among the types it inherits
    /// from, so only classes can conform to it.
    pub(crate) fn is_class_bound(&self) -> bool {
        if self.kind != "swift.protocol" {
            return false;
        }
        let rest = self.rest().unwrap_or("");
        let Some(at) = Types::BRACKETS.find_top(rest, " : ") else {
            return false;
        };
        let inherited = rest[at + 3..].split(" where ").next().unwrap_or("");
        let parts = Types::BRACKETS.split_trimmed(inherited, ',', true);
        parts
            .iter()
            .any(|part| matches!(collapse_whitespace(part).as_str(), "AnyObject" | "class"))
    }

    /// Whether an associated type writes a default: `associatedtype Item = Int`.
    pub(crate) fn has_associated_default(&self) -> bool {
        self.kind == "swift.associatedtype" && self.alias_type().is_some()
    }

    /// The raw value of an enum case: the text after its `=`.
    pub(crate) fn raw_value(&self) -> Option<String> {
        let rest = self.rest()?;
        let at = Types::BRACKETS.find_top(rest, " = ")?;
        Some(collapse_whitespace(&rest[at + 3..]))
    }

    /// The type text of a property or variable: what follows its `:`, without a `where` clause,
    /// an accessor block or an initial value.
    pub(crate) fn property_type(&self) -> Option<String> {
        let rest = self.rest()?;
        let at = Types::BRACKETS.find_top(rest, ":")?;
        let ty = [" where ", " {", " = "]
            .iter()
            .fold(rest[at + 1..].trim(), |ty, end| {
                Types::BRACKETS
                    .find_top(ty, end)
                    .map_or(ty, |e| &ty[..e])
                    .trim()
            });
        Some(collapse_whitespace(ty))
    }

    /// The type a type alias stands for: the text after its `=`, without a `where` clause.
    pub(crate) fn alias_type(&self) -> Option<&str> {
        let at = Types::BRACKETS.find_top(&self.text, " = ")?;
        self.text[at + 3..].split(" where ").next()
    }
}

/// One requirement of a `where` clause: `T : Hashable` is a conformance, `T == U` a same-type
/// requirement.
#[derive(Clone, Copy)]
struct Constraint<'a> {
    /// `conformance` or `sameType`.
    kind: &'static str,
    /// The constrained name.
    lhs: &'a str,
    /// The bound, or the type it must equal.
    rhs: &'a str,
}

impl<'a> Constraint<'a> {
    /// The requirement a clause part writes, or none for a part that is neither form.
    fn parse(text: &'a str) -> Option<Self> {
        let (kind, (lhs, rhs)) = match text.split_once(" == ") {
            Some(sides) => ("sameType", sides),
            None => ("conformance", text.split_once(" : ")?),
        };
        Some(Self {
            kind,
            lhs: lhs.trim(),
            rhs: rhs.trim(),
        })
    }

    /// Whether the requirement bounds its name, as a conformance does.
    fn is_bound(&self) -> bool {
        self.kind == "conformance"
    }

    /// The requirement as the symbol-graph format writes it.
    fn json(&self) -> Value {
        json!({"kind": self.kind, "lhs": self.lhs, "rhs": self.rhs})
    }
}

/// What a callable's declaration gives: its parameters with their call-site labels, and its tail.
#[derive(Default)]
pub(crate) struct Callable {
    /// The parameters, in order.
    pub(crate) params: Vec<Param>,
    /// The call-site label of each parameter, `_` for none.
    pub(crate) labels: Vec<String>,
    /// Whether the callable is `async`.
    is_async: bool,
    /// Whether the callable is `rethrows`.
    rethrows: bool,
    /// The thrown types: `any Error` for a plain `throws`, the written type for typed throws.
    pub(crate) throws: Vec<TypeRef>,
    /// The return type, when one is written.
    pub(crate) returns: Option<TypeRef>,
}

impl Callable {
    /// The tail `[async] [throws|rethrows[(T)]] [-> R] [where ...]` that follows the parameter
    /// list, with no parameters.
    fn tail(after: &str, types: &Types) -> Self {
        let (pre, returns) = match Types::BRACKETS.find_top(after, "->") {
            Some(at) => (&after[..at], Some(after[at + 2..].trim())),
            None => (after, None),
        };
        let pre = Types::BRACKETS
            .find_top(pre, "where ")
            .map_or(pre, |at| &pre[..at]);
        let thrown = ["rethrows", "throws"]
            .into_iter()
            .find_map(|word| pre.find(word).map(|at| (word, at + word.len())));
        let returns = returns
            .map(|r| {
                collapse_whitespace(
                    Types::BRACKETS
                        .find_top(r, " where ")
                        .map_or(r, |w| &r[..w]),
                )
            })
            .filter(|r| !r.is_empty());
        Self {
            is_async: pre
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| w == "async"),
            rethrows: matches!(thrown, Some(("rethrows", _))),
            throws: thrown
                .map(|(_, end)| Self::thrown(&pre[end..], types))
                .into_iter()
                .collect(),
            returns: returns.map(|r| types.parse(&r)),
            ..Self::default()
        }
    }

    /// The type after `throws` or `rethrows`: the parenthesised type, or `any Error`.
    fn thrown(after: &str, types: &Types) -> TypeRef {
        let inner = after.trim_start().strip_prefix('(');
        match inner.and_then(|inner| inner.find(')').map(|end| &inner[..end])) {
            Some(inner) => types.parse(inner.trim()),
            None => TypeRef::text("any Error"),
        }
    }

    /// One parameter chunk such as `_ value: Int = 0`, at position `at`, with its call-site label.
    /// An unnamed parameter is `_<position>` with the label `_`. `...` makes it variadic, `inout`
    /// by reference, a function type a block, no label positional, and anything else a keyword.
    fn param(chunk: &str, at: usize, types: &Types) -> (Param, String) {
        let (names, rest) = match Types::BRACKETS.find_top(chunk, ":") {
            Some(colon) => (chunk[..colon].trim(), chunk[colon + 1..].trim()),
            None => ("", chunk.trim()),
        };
        let (label, name) = match names.split_whitespace().collect::<Vec<_>>()[..] {
            [] => ("_".to_string(), format!("_{at}")),
            [one] => (one.to_string(), one.to_string()),
            [label, name, ..] => (label.to_string(), name.to_string()),
        };
        let (ty, default) = match Types::BRACKETS.find_top(rest, " = ") {
            Some(eq) => (rest[..eq].trim(), Some(rest[eq + 3..].trim().to_string())),
            None => (rest, None),
        };
        let inout = ty.strip_prefix("inout ").map(str::trim);
        let ty = inout.unwrap_or(ty);
        let variadic = ty.strip_suffix("...").map(str::trim);
        let ty = variadic.unwrap_or(ty);
        let kind = if variadic.is_some() {
            ParamKind::Variadic
        } else if inout.is_some() {
            ParamKind::ByRef
        } else if Self::is_closure(ty) {
            ParamKind::Block
        } else if label == "_" {
            ParamKind::PositionalOnly
        } else {
            ParamKind::KeywordOnly
        };
        let param = Param {
            name,
            kind,
            ty: (!ty.is_empty()).then(|| types.parse(ty)),
            optional: default.is_some(),
            default,
        };
        (param, label)
    }

    /// Whether a parameter type is a function type, leading attributes such as `@escaping` and a
    /// trailing optional mark aside.
    fn is_closure(ty: &str) -> bool {
        let ty = Self::unattributed(ty.trim()).trim_end_matches(['?', '!']);
        let bare = ty.trim_start_matches('(').trim_end_matches(')');
        Types::BRACKETS.find_top(ty, "->").is_some()
            || Types::BRACKETS.find_top(bare, "->").is_some()
    }

    /// The type text after any leading `@attribute` words.
    fn unattributed(ty: &str) -> &str {
        match ty.strip_prefix('@') {
            Some(rest) => Self::unattributed(rest.split_once(' ').map_or("", |x| x.1).trim()),
            None => ty,
        }
    }

    /// The type a plain or typed `throws` writes: `any Error` for a bare `throws`. A `rethrows`
    /// callable throws only what its closure throws, so it has none.
    pub(crate) fn thrown_type(&self) -> Option<&str> {
        let thrown = self.throws.first().filter(|_| !self.rethrows)?;
        Some(thrown.text.as_str())
    }

    /// The `async` and `rethrows` modifiers the tail writes.
    pub(crate) fn modifiers(&self) -> Vec<String> {
        let words = [(self.is_async, "async"), (self.rethrows, "rethrows")];
        let on = words.into_iter().filter(|(on, _)| *on);
        on.map(|(_, word)| word.to_string()).collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "decl.test.rs"]
mod tests;
