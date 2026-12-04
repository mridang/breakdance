//! Type names: the naming context of one parse (the classes it knows and the package root), the
//! parse of one type expression into a `TypeRef`, the namespaces of class names, the depth-aware
//! split of a type text, the scope of type parameters, and the tables of pseudo-types and
//! standard library classes.

use crate::model::*;
use std::collections::BTreeMap;

/// Names that PHP docblocks and types use as pseudo-types; they are builtin and never resolved.
const PSEUDO: &[&str] = &[
    "int",
    "integer",
    "string",
    "bool",
    "boolean",
    "float",
    "double",
    "array",
    "mixed",
    "void",
    "null",
    "never",
    "object",
    "callable",
    "iterable",
    "self",
    "static",
    "parent",
    "false",
    "true",
    "resource",
    "scalar",
    "numeric",
    "list",
    "non-empty-array",
    "non-empty-list",
    "class-string",
    "callable-string",
    "positive-int",
    "negative-int",
    "non-empty-string",
    "numeric-string",
    "array-key",
    "int-mask",
    "key-of",
    "value-of",
    "literal-string",
    "truthy-string",
    "$this",
];

/// Well-known standard library class names, read as builtin when no class in the input claims them.
const STDLIB: &[&str] = &[
    "ArrayAccess",
    "ArrayIterator",
    "ArrayObject",
    "BackedEnum",
    "Closure",
    "Countable",
    "DateInterval",
    "DateTime",
    "DateTimeImmutable",
    "DateTimeInterface",
    "DateTimeZone",
    "Error",
    "Exception",
    "Generator",
    "InvalidArgumentException",
    "Iterator",
    "IteratorAggregate",
    "JsonException",
    "JsonSerializable",
    "LengthException",
    "LogicException",
    "OutOfBoundsException",
    "OutOfRangeException",
    "OverflowException",
    "RangeException",
    "RuntimeException",
    "SplFileObject",
    "SplObjectStorage",
    "Stringable",
    "Throwable",
    "Traversable",
    "TypeError",
    "UnderflowException",
    "UnexpectedValueException",
    "UnitEnum",
    "ValueError",
    "WeakMap",
    "BadFunctionCallException",
    "BadMethodCallException",
    "DomainException",
    "stdClass",
];

/// The naming context of one parse: the known classes and the package root used to resolve type
/// names.
pub(crate) struct Ctx {
    /// Lowercase fully qualified name to the canonical fully qualified name.
    pub(crate) classes: BTreeMap<String, String>,
    /// The longest namespace prefix shared by every class name.
    pub(crate) package: String,
}

impl Ctx {
    /// The context of a set of class names: each class is known by its name, and the package is the
    /// longest namespace prefix the names share.
    pub(crate) fn new(names: &[&str]) -> Self {
        Self {
            classes: names
                .iter()
                .map(|n| (n.to_ascii_lowercase(), n.to_string()))
                .collect(),
            package: Namespace::common(names),
        }
    }

    /// Parses a native or docblock type into a [`TypeRef`]. `fq` marks a name already fully
    /// qualified, `ns` is the namespace the type is written in, and `nullable` overrides the
    /// nullable flag read from the text.
    pub(crate) fn type_ref(
        &self,
        text: &str,
        fq: bool,
        ns: &str,
        nullable: Option<bool>,
    ) -> TypeRef {
        TypeExpr::new(self, fq, ns).resolve(text, nullable)
    }

    /// Where a type name comes from: a builtin, a class in the input, a name under the package,
    /// external, or unknown when a short name cannot be placed.
    pub(crate) fn origin(&self, name: &str, fq: bool, ns: &str) -> (Origin, Option<String>) {
        let bare = name.trim_start_matches('\\');
        let lower = bare.to_ascii_lowercase();
        if PSEUDO.contains(&lower.as_str()) {
            return (Origin::Builtin, None);
        }
        let global = fq || name.starts_with('\\');
        let candidates: Vec<String> = if global || ns.is_empty() {
            vec![bare.to_string()]
        } else {
            vec![format!("{ns}\\{bare}"), bare.to_string()]
        };
        let known = candidates
            .iter()
            .find_map(|c| self.classes.get(&c.to_ascii_lowercase()));
        if let Some(target) = known {
            return (Origin::Internal, Some(target.clone()));
        }
        if STDLIB.iter().any(|s| s.eq_ignore_ascii_case(bare)) && (global || !bare.contains('\\')) {
            return (Origin::Builtin, None);
        }
        if !bare.contains('\\') {
            return if global {
                (Origin::Builtin, None)
            } else {
                (Origin::Unknown, None)
            };
        }
        if !self.package.is_empty() && bare.starts_with(&format!("{}\\", self.package)) {
            return (Origin::Internal, None);
        }
        (Origin::External, None)
    }
}

/// One type expression to resolve, with the naming it is written in.
pub(crate) struct TypeExpr<'a> {
    /// The naming context.
    ctx: &'a Ctx,
    /// Whether the names are already fully qualified.
    fq: bool,
    /// The namespace the type is written in.
    ns: &'a str,
}

impl<'a> TypeExpr<'a> {
    /// Wraps one type expression with its naming.
    pub(crate) fn new(ctx: &'a Ctx, fq: bool, ns: &'a str) -> Self {
        Self { ctx, fq, ns }
    }

    /// The type with its nullable flag: the given one, or one read from the text (a `?` prefix or a
    /// `null` member of a union).
    pub(crate) fn resolve(&self, text: &str, nullable: Option<bool>) -> TypeRef {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let parsed = self.parse(&text);
        let computed = || {
            parsed.text.starts_with('?')
                || DepthSplit::new(&parsed.text, '|')
                    .parts()
                    .iter()
                    .any(|p| p.eq_ignore_ascii_case("null"))
        };
        TypeRef {
            nullable: nullable.or(parsed.nullable).or_else(|| Some(computed())),
            ..parsed
        }
    }

    /// Parses one type expression, splitting unions, intersections, nullable and generic forms.
    fn parse(&self, text: &str) -> TypeRef {
        let text = text.trim();
        let unions = DepthSplit::new(text, '|').parts();
        if unions.len() > 1 {
            return TypeRef {
                args: unions.iter().map(|p| self.parse(p)).collect(),
                ..TypeRef::text(text)
            };
        }
        let inters = DepthSplit::new(text, '&').parts();
        if inters.len() > 1 {
            return TypeRef {
                args: inters.iter().map(|p| self.parse(p)).collect(),
                ..TypeRef::text(text)
            };
        }
        if let Some(rest) = text.strip_prefix('?') {
            return TypeRef {
                text: text.to_string(),
                nullable: Some(true),
                ..self.parse(rest)
            };
        }
        if text.starts_with('(') && text.ends_with(')') {
            return self.parse(&text[1..text.len() - 1]);
        }
        if let Some(inner) = text.strip_suffix("[]") {
            return TypeRef {
                origin: Origin::Builtin,
                args: vec![self.parse(inner)],
                ..TypeRef::text(text)
            };
        }
        let (base, args) = match text.find('<') {
            Some(i) if text.ends_with('>') => (&text[..i], Some(&text[i + 1..text.len() - 1])),
            _ => (text, None),
        };
        let (origin, target) = self.ctx.origin(base, self.fq, self.ns);
        TypeRef {
            origin,
            target,
            args: args.map_or_else(Vec::new, |a| {
                DepthSplit::new(a, ',')
                    .parts()
                    .iter()
                    .map(|p| self.parse(p))
                    .collect()
            }),
            ..TypeRef::text(text)
        }
    }
}

/// The namespace part of a fully qualified name, borrowed from the name.
pub(crate) struct Namespace<'a>(&'a str);

impl<'a> Namespace<'a> {
    /// The namespace of a fully qualified class name, or the empty string at the top level.
    pub(crate) fn of(fqcn: &'a str) -> Self {
        Self(fqcn.rsplit_once('\\').map_or("", |(n, _)| n))
    }

    /// The namespace as text.
    pub(crate) fn as_str(&self) -> &'a str {
        self.0
    }

    /// The longest namespace prefix shared by all the given class names, used as the package name.
    pub(crate) fn common(names: &[&str]) -> String {
        names
            .iter()
            .map(|n| {
                Namespace::of(n)
                    .as_str()
                    .split('\\')
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            })
            .reduce(|prefix, segs| {
                prefix
                    .iter()
                    .zip(segs.iter())
                    .take_while(|(a, b)| a == b)
                    .map(|(a, _)| *a)
                    .collect()
            })
            .unwrap_or_default()
            .join("\\")
    }
}

/// A type text and the separator to split it on.
pub(crate) struct DepthSplit<'a> {
    /// The type text.
    text: &'a str,
    /// The separator, which counts only at nesting depth 0.
    sep: char,
}

/// The state of a split: the parts so far, the part being read and the nesting depth.
#[derive(Default)]
struct Split {
    /// The finished parts.
    parts: Vec<String>,
    /// The part being read.
    cur: String,
    /// The bracket depth at the current character.
    depth: i32,
}

/// Reads one character of a type text into the split.
fn split_step(st: Split, ch: char, sep: char) -> Split {
    let depth = match ch {
        '<' | '(' | '{' | '[' => st.depth + 1,
        '>' | ')' | '}' | ']' => st.depth - 1,
        _ => st.depth,
    };
    if ch == sep && depth == 0 {
        Split {
            parts: [st.parts, vec![st.cur.trim().to_string()]].concat(),
            cur: String::new(),
            depth,
        }
    } else {
        Split {
            parts: st.parts,
            cur: format!("{}{ch}", st.cur),
            depth,
        }
    }
}

impl<'a> DepthSplit<'a> {
    /// Splits the text on `sep` when it is not nested in brackets.
    pub(crate) fn new(text: &'a str, sep: char) -> Self {
        Self { text, sep }
    }

    /// The parts, each trimmed. Brackets `<>`, `()`, `{}` and `[]` raise the depth.
    pub(crate) fn parts(&self) -> Vec<String> {
        let st = self
            .text
            .chars()
            .fold(Split::default(), |st, ch| split_step(st, ch, self.sep));
        [st.parts, vec![st.cur.trim().to_string()]].concat()
    }
}

/// The type parameters in scope of a symbol, and the marking of each reference to one as a
/// `TypeParam` with no target.
#[derive(Default)]
pub(crate) struct Scope(Vec<String>);

impl Scope {
    /// The scope of a declaration with the given type parameters.
    pub(crate) fn of(own: &[TypeParam]) -> Scope {
        Scope(own.iter().map(|t| t.name.clone()).collect())
    }

    /// This scope followed by the outer scope (a class's, for a member of it).
    pub(crate) fn with(self, outer: &Scope) -> Scope {
        Scope(self.0.into_iter().chain(outer.0.iter().cloned()).collect())
    }

    /// Whether the scope holds no type parameter.
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether `name` is a type parameter in scope.
    fn contains(&self, name: &str) -> bool {
        self.0.iter().any(|n| n == name)
    }

    /// The type with `TypeParam` (no target) on every reference to a type parameter in scope,
    /// nested arguments included.
    pub(crate) fn mark(&self, t: TypeRef) -> TypeRef {
        let in_scope = self.contains(t.text.trim_start_matches('?'));
        let args = t.args.into_iter().map(|a| self.mark(a)).collect();
        TypeRef {
            origin: if in_scope {
                Origin::TypeParam
            } else {
                t.origin
            },
            target: if in_scope { None } else { t.target },
            args,
            ..t
        }
    }

    /// Applies [`Scope::mark`] to every typed field of a symbol.
    fn mark_symbol(&self, s: Symbol) -> Symbol {
        let ty = s.ty.map(|t| self.mark(t));
        let supertypes = s
            .supertypes
            .into_iter()
            .map(|sup| Supertype {
                ty: self.mark(sup.ty),
                ..sup
            })
            .collect();
        let signature = s.signature.map(|sig| Signature {
            params: sig
                .params
                .into_iter()
                .map(|p| Param {
                    ty: p.ty.map(|t| self.mark(t)),
                    ..p
                })
                .collect(),
            returns: sig.returns.map(|t| self.mark(t)),
            throws: sig.throws.into_iter().map(|t| self.mark(t)).collect(),
        });
        Symbol {
            ty,
            supertypes,
            signature,
            ..s
        }
    }

    /// Marks every symbol with the type parameters in scope of it: its own, then those of the class
    /// that declares it. A class's own type parameters are scoped over its members.
    pub(crate) fn mark_all(symbols: Vec<Symbol>) -> Vec<Symbol> {
        let class_scopes: BTreeMap<String, Scope> = symbols
            .iter()
            .filter(|s| !s.type_params.is_empty())
            .map(|s| (s.id.clone(), Scope::of(&s.type_params)))
            .collect();
        symbols
            .into_iter()
            .map(|s| {
                let own = Scope::of(&s.type_params);
                let scope = match s.parent.as_ref().and_then(|p| class_scopes.get(p)) {
                    Some(outer) => own.with(outer),
                    None => own,
                };
                if scope.is_empty() {
                    s
                } else {
                    scope.mark_symbol(s)
                }
            })
            .collect()
    }
}
