//! C# declaration text as DocFX prints it: the attribute lines, the access and modifier keywords,
//! and what the text after them says about parameters, return type, constraints, accessors and
//! values.

use super::types::Types;
use crate::base::html::{Brackets, angle_contents, leading_annotations};
use crate::model::Deprecation;

/// One C# declaration: its text, its keywords and the text after them.
#[derive(Clone, Default)]
pub(crate) struct Decl<'a> {
    /// The whole declaration, attribute lines included.
    text: &'a str,
    /// The access keyword as written; `protected internal` and `private protected` are one.
    pub(crate) access: Option<String>,
    /// The modifier keywords, in order.
    pub(crate) modifiers: Vec<String>,
    /// The text after the keywords.
    pub(crate) rest: &'a str,
}

impl<'a> Decl<'a> {
    /// Brackets with angles, where the `>` of `->` and `=>` closes nothing.
    const BRACKETS: Brackets = Brackets::with_angles(&["->", "=>"]);

    /// The access keywords a declaration may start with.
    const ACCESS: [&'static str; 4] = ["public", "protected", "internal", "private"];

    /// The modifier keywords a declaration may carry.
    const MODIFIERS: &'static str = "static abstract virtual override sealed const readonly new \
        extern partial async unsafe volatile required file ref";

    /// The declaration of a text, its keywords read past the attribute lines.
    pub(crate) fn new(text: &'a str) -> Self {
        let blank = Self {
            text,
            ..Self::default()
        };
        blank.keywords(Self::unattributed(text).trim_start())
    }

    /// The text after its leading `[...]` attribute lists.
    fn unattributed(text: &str) -> &str {
        leading_annotations(text, &["["]).1
    }

    /// The declaration with the keywords at the front of `s` read, one word at a time.
    fn keywords(self, s: &'a str) -> Self {
        let (word, after) = s.split_once(char::is_whitespace).unwrap_or((s, ""));
        let after = after.trim_start();
        let (next, tail) = after.split_once(char::is_whitespace).unwrap_or((after, ""));
        match (word, next) {
            ("protected", "internal") | ("private", "protected") => Self {
                access: Some(format!("{word} {next}")),
                ..self
            }
            .keywords(tail.trim_start()),
            _ if Self::ACCESS.contains(&word) => Self {
                access: Some(word.to_string()),
                ..self
            }
            .keywords(after),
            _ if Self::MODIFIERS.split(' ').any(|m| m == word) => Self {
                modifiers: self.modifiers.into_iter().chain([word.into()]).collect(),
                ..self
            }
            .keywords(after),
            _ => Self { rest: s, ..self },
        }
    }

    /// The parts of a text at its top-level commas, trimmed. Empty parts are kept, since `<,>`
    /// counts them, except a last one.
    pub(crate) fn split(text: &str) -> Vec<String> {
        let parts = Self::BRACKETS.split_trimmed(text, ',', true);
        match parts.split_last() {
            Some((last, init)) if last.is_empty() => init.to_vec(),
            _ => parts,
        }
    }

    /// The byte index of the first top-level `=` that is no comparison or lambda arrow.
    fn assignment(s: &str) -> Option<usize> {
        Self::BRACKETS.top_starts(s).into_iter().find(|&i| {
            s[i..].starts_with('=')
                && !"=<>!".contains(s[..i].chars().next_back().unwrap_or(' '))
                && !"=>".contains(s[i + 1..].chars().next().unwrap_or(' '))
        })
    }

    /// The attributes written in front of the declaration.
    pub(crate) fn attributes(&self) -> Attrs {
        Attrs(
            leading_annotations(self.text, &["["])
                .0
                .iter()
                .flat_map(|list| Self::split(&list[1..list.len() - 1]))
                .map(|item| Attr::parse(&item))
                .collect(),
        )
    }

    /// True when a modifier keyword is written.
    pub(crate) fn has(&self, modifier: &str) -> bool {
        self.modifiers.iter().any(|m| m == modifier)
    }

    /// The parameter list of a callable, or the bracketed list of an indexer.
    fn list(&self) -> Option<&'a str> {
        let open = match self.rest.find("this[") {
            Some(at) => at + 4,
            None => Self::open(self.rest, 0, None)?,
        };
        let close = Brackets::default().matching_close(self.rest, open)?;
        Some(&self.rest[open + 1..close])
    }

    /// The index of the first `(` outside angle brackets after a code character other than `(`
    /// or `,`, searched from `at` at angle depth `angle` after the code character `prev`.
    fn open(s: &str, angle: i32, prev: Option<char>) -> Option<usize> {
        let c = s.chars().next()?;
        if c == '(' && angle == 0 && prev.is_some_and(|p| p != '(' && p != ',') {
            return Some(0);
        }
        let angle = angle + i32::from(c == '<') - i32::from(c == '>');
        let prev = if c.is_whitespace() { prev } else { Some(c) };
        Self::open(&s[c.len_utf8()..], angle, prev).map(|at| at + c.len_utf8())
    }

    /// The parameters the declaration lists.
    pub(crate) fn params(&self) -> Vec<Param> {
        let items = self.list().map(Self::split).unwrap_or_default();
        items.into_iter().map(Param).collect()
    }

    /// The return type as shown, for a member of `kind`; none for a constructor.
    pub(crate) fn returns(&self, kind: &str) -> Option<String> {
        let s = self.rest.trim();
        let ty = match kind {
            "constructor" => return None,
            "operator" => {
                let at = s.find("operator ")?;
                let before = s[..at].trim();
                if before.is_empty() || before == "implicit" || before == "explicit" {
                    let after = &s[at + "operator ".len()..];
                    after[..after.find('(').unwrap_or(after.len())].trim()
                } else {
                    before
                }
            }
            _ => {
                let s = s.strip_prefix("event ").unwrap_or(s);
                let end = s.find(['(', '{', ';', '=', '[']).unwrap_or(s.len());
                let head = s[..end].trim();
                if kind == "property" && s[end..].starts_with('[') {
                    head.strip_suffix("this").unwrap_or(head).trim()
                } else {
                    head.rfind(char::is_whitespace)
                        .map_or("", |at| head[..at].trim())
                }
            }
        };
        (!ty.is_empty()).then(|| ty.to_string())
    }

    /// The `where T : a, b` clauses, as each parameter name and its constraints.
    pub(crate) fn constraints(&self) -> Vec<(String, Vec<String>)> {
        let Some(at) = self.rest.find("where ") else {
            return vec![];
        };
        self.rest[at + 6..]
            .split(" where ")
            .filter_map(|clause| {
                let (name, bounds) = clause.split_once(':')?;
                let bounds = Self::split(bounds).into_iter().filter(|b| !b.is_empty());
                Some((name.trim().to_string(), bounds.collect()))
            })
            .collect()
    }

    /// The `in` or `out` variance of each type parameter after the type's name.
    pub(crate) fn variance(&self) -> Vec<Option<String>> {
        let (_, after) = self.rest.split_once(' ').unwrap_or_default();
        let after = after.trim_start();
        let name = after.find(|c: char| !(c.is_alphanumeric() || c == '_'));
        let generics = &after[name.unwrap_or(after.len())..];
        let inner = angle_contents(generics).filter(|_| generics.starts_with('<'));
        let params = inner.map(Self::split).unwrap_or_default();
        let words = params.iter().filter_map(|p| p.split(' ').next());
        let variance = |v: &str| (v == "in" || v == "out").then(|| v.to_string());
        words.map(variance).collect()
    }

    /// The CLR name of an enum's underlying type, `System.Int32` when none is written.
    pub(crate) fn underlying(&self) -> String {
        let head = self.rest.split('{').next().unwrap_or(self.rest);
        let under = head.split_once(':').map_or("", |(_, under)| under.trim());
        let integer =
            |c: &String| !c.ends_with("Ptr") && (c.contains("Int") || c.ends_with("Byte"));
        let clr = Types::keyword(under).filter(integer);
        clr.unwrap_or_else(|| "System.Int32".into())
    }

    /// A property's getter and setter visibility, each none when missing, and whether the setter
    /// is `init`. An accessor with no keyword takes the property's visibility `vis`.
    pub(crate) fn accessors(&self, vis: &str) -> (Option<String>, Option<String>, bool) {
        let Some(open) = self.rest.find('{') else {
            return (None, None, false);
        };
        let close = self.rest.rfind('}').unwrap_or(self.rest.len());
        let statements = self.rest[open + 1..close].split(';');
        statements.fold((None, None, false), |(get, set, init), statement| {
            let words: Vec<&str> = statement.split_whitespace().collect();
            let own = words.iter().find(|w| Self::ACCESS.contains(w));
            let access = own.map_or(vis, |w| w).to_string();
            match words.last() {
                Some(&"get") => (Some(access), set, init),
                Some(&"set") => (get, Some(access), init),
                Some(&"init") => (get, Some(access), true),
                _ => (get, set, init),
            }
        })
    }

    /// The value after a top-level `=`, as a constant or enum case writes it.
    pub(crate) fn value(&self) -> Option<String> {
        Self::assignment(self.rest).map(|at| self.rest[at + 1..].trim().to_string())
    }

    /// A delegate's `Invoke` as a method declaration, and the return type it shows; none when
    /// the declaration is no delegate.
    pub(crate) fn invoke(&self) -> Option<(String, String)> {
        let rest = self.rest.strip_prefix("delegate ")?.trim_start();
        let paren = rest.find('(')?;
        let head = rest[..paren].trim();
        let (ret, _) = head.rsplit_once(char::is_whitespace).unwrap_or_default();
        let ret = ret.trim();
        Some((format!("public {ret} Invoke{}", &rest[paren..]), ret.into()))
    }
}

/// One parameter of a declaration, as written.
pub(crate) struct Param(String);

impl Param {
    /// The parameter after its attributes.
    fn body(&self) -> &str {
        Decl::unattributed(&self.0).trim()
    }

    /// The by-reference keyword, the `this` flag and the text after the keywords. Only the first
    /// of `ref`, `out`, `in` and `params` counts; `scoped` and `readonly` are passed over.
    fn head(s: &str, keyword: Option<String>, this: bool) -> (Option<String>, bool, &str) {
        let (word, after) = s.split_once(char::is_whitespace).unwrap_or((s, ""));
        match word {
            "ref" | "out" | "in" | "params" if keyword.is_none() => {
                Self::head(after.trim_start(), Some(word.into()), this)
            }
            "this" => Self::head(after.trim_start(), keyword, true),
            "scoped" | "readonly" => Self::head(after.trim_start(), keyword, this),
            _ => (keyword, this, s),
        }
    }

    /// The by-reference keyword (`ref`, `out`, `in` or `params`).
    pub(crate) fn modifier(&self) -> Option<String> {
        Self::head(self.body(), None, false).0
    }

    /// True for the receiver of an extension method.
    pub(crate) fn this(&self) -> bool {
        Self::head(self.body(), None, false).1
    }

    /// The default value as written.
    pub(crate) fn default(&self) -> Option<String> {
        let rest = Self::head(self.body(), None, false).2;
        Decl::assignment(rest).map(|at| rest[at + 1..].trim().to_string())
    }

    /// The first keyword of the parameter, as the page reads it: the first of `ref`, `out`, `in`,
    /// `params`, `this` and `scoped`, and the text after them.
    fn shown(s: &str, first: Option<String>) -> (Option<String>, &str) {
        let (word, after) = s.split_once(char::is_whitespace).unwrap_or((s, ""));
        match word {
            "ref" | "out" | "in" | "params" | "this" | "scoped" => {
                Self::shown(after.trim_start(), first.or(Some(word.into())))
            }
            _ => (first, s),
        }
    }

    /// The first keyword, the type as shown and the name of the parameter.
    pub(crate) fn parts(&self) -> (Option<String>, String, String) {
        let s = self.body();
        let s = Decl::assignment(s).map_or(s, |at| s[..at].trim_end());
        let (first, s) = Self::shown(s, None);
        let (ty, name) = s.rsplit_once(char::is_whitespace).unwrap_or(("", s));
        let name = name.trim().trim_start_matches('@');
        (first, ty.trim().to_string(), name.to_string())
    }
}

/// An attribute of a declaration: its type as the CLR names it, and its arguments as text.
pub(crate) struct Attr {
    /// The attribute type, such as `System.ObsoleteAttribute`.
    ty: String,
    /// The arguments: a string without its quotes, an enum member by its name.
    args: Vec<String>,
}

impl Attr {
    /// The attribute an item such as `Obsolete("m", error: true)` gives.
    fn parse(item: &str) -> Self {
        let item = item.trim();
        let (name, args) = item.split_once('(').unwrap_or((item, ""));
        let args = Decl::split(args.trim_end().trim_end_matches(')'));
        Self {
            ty: Self::type_name(name.trim()),
            args: args.iter().map(|a| Self::argument(a)).collect(),
        }
    }

    /// The CLR type of an attribute name.
    fn type_name(name: &str) -> String {
        match name {
            "NullableContext" | "Nullable" | "CompilerGenerated" | "IsReadOnly" => {
                format!("System.Runtime.CompilerServices.{name}Attribute")
            }
            "Obsolete" => "System.ObsoleteAttribute".into(),
            "Flags" => "System.FlagsAttribute".into(),
            "EditorBrowsable" => "System.ComponentModel.EditorBrowsableAttribute".into(),
            "DefaultMember" => "System.Reflection.DefaultMemberAttribute".into(),
            n if n.contains('.') || n.ends_with("Attribute") => n.into(),
            n => format!("{n}Attribute"),
        }
    }

    /// An argument as text: a named argument gives its value, a string loses its quotes and an
    /// enum member keeps only its own name.
    fn argument(a: &str) -> String {
        let named = a.split_once(':').filter(|(key, _)| {
            let key = key.trim();
            !key.is_empty() && key.chars().all(|c| c.is_alphanumeric() || c == '_')
        });
        let v = named.map_or(a, |(_, v)| v).trim();
        if let Some(text) = v.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
            return text.replace("\\\"", "\"");
        }
        match v.rsplit_once('.') {
            Some((_, last)) if !v.contains('"') => last.into(),
            _ => v.into(),
        }
    }
}

/// The attributes of one declaration.
pub(crate) struct Attrs(Vec<Attr>);

impl Attrs {
    /// The first attribute whose type ends with `suffix`.
    fn find(&self, suffix: &str) -> Option<&Attr> {
        self.0.iter().find(|a| a.ty.ends_with(suffix))
    }

    /// True when an attribute's type ends with `suffix`.
    pub(crate) fn has(&self, suffix: &str) -> bool {
        self.find(suffix).is_some()
    }

    /// The nullable context a `NullableContext` attribute sets.
    pub(crate) fn context(&self) -> Option<u8> {
        let attr = self.find("NullableContextAttribute")?;
        attr.args.first()?.parse().ok()
    }

    /// The deprecation an `Obsolete` attribute gives; `error: true` is a removal.
    pub(crate) fn deprecation(&self) -> Option<Deprecation> {
        let a = self.find("ObsoleteAttribute")?;
        let for_removal = a
            .args
            .get(1)
            .is_some_and(|x| x.eq_ignore_ascii_case("true"));
        Some(Deprecation {
            message: a.args.first().filter(|m| !m.is_empty()).cloned(),
            since: None,
            for_removal,
        })
    }

    /// True when `EditorBrowsable(Never)` hides the declaration from editors.
    pub(crate) fn hidden(&self) -> bool {
        self.0.iter().any(|a| {
            a.ty.ends_with("EditorBrowsableAttribute")
                && a.args.first().is_some_and(|x| x == "1" || x == "Never")
        })
    }

    /// True for a `[Flags]` enum.
    pub(crate) fn flags(&self) -> bool {
        self.0.iter().any(|a| a.ty == "System.FlagsAttribute")
    }

    /// The attributes as annotations, leaving out the compiler-only ones.
    pub(crate) fn annotations(&self) -> Vec<String> {
        let noise = "NullableAttribute NullableContextAttribute CompilerGeneratedAttribute";
        let compiler = |a: &&Attr| {
            let name = a.ty.strip_prefix("System.Runtime.CompilerServices.");
            name.is_some_and(|n| noise.split(' ').any(|x| n.ends_with(x)))
        };
        let kept = self.0.iter().filter(|a| !compiler(a));
        kept.map(|a| match a.args.as_slice() {
            [] => a.ty.clone(),
            args => format!("{}({})", a.ty, args.join(", ")),
        })
        .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "decl.test.rs"]
mod tests;
