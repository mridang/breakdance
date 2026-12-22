//! Conversion of the page objects into a snapshot: the walk over modules, classes and functions,
//! and the names, types, visibility and inherited members each symbol carries. The walk returns
//! the symbols it emits, so the order of the output is the order of the walk.

use super::ext::Inherited;
use super::model::{ArgKind, Item, NOT_TOTAL, Object, Parameter, Place};
use crate::base::convert::{Ext, Names, Scope, SnapshotBuilder, TypeSyntax};
use crate::model::{
    Deprecation, Kind, Origin, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype,
    Symbol, TypeRef, Visibility,
};
use std::collections::{BTreeMap, BTreeSet};

/// The names the adapter reads as builtins.
const BUILTINS: &[&str] = &[
    "None",
    "str",
    "int",
    "float",
    "bool",
    "bytes",
    "bytearray",
    "complex",
    "list",
    "dict",
    "set",
    "frozenset",
    "tuple",
    "object",
    "type",
    "range",
    "slice",
    "memoryview",
    "Exception",
    "BaseException",
    "NotImplemented",
    "Ellipsis",
    "callable",
    "property",
    "super",
    "any",
];

/// The standard-library modules the adapter reads as builtin origins.
const STDLIB: &[&str] = &[
    "builtins",
    "typing",
    "typing_extensions",
    "collections",
    "abc",
    "enum",
    "dataclasses",
    "datetime",
    "decimal",
    "pathlib",
    "re",
    "os",
    "sys",
    "json",
    "functools",
    "types",
    "uuid",
    "contextlib",
    "io",
    "itertools",
    "logging",
    "warnings",
    "asyncio",
    "inspect",
    "numbers",
    "fractions",
    "string",
    "time",
    "threading",
    "urllib",
    "http",
    "email",
    "base64",
    "hashlib",
    "copy",
    "operator",
    "secrets",
    "socket",
    "ssl",
    "tempfile",
    "weakref",
    "queue",
    "array",
    "ipaddress",
    "zoneinfo",
    "concurrent",
    "collections.abc",
    "__future__",
];

/// The type-text rules of Python: dotted names, square-bracket generics, and no nullable marker.
/// Origins are resolved by [`Converter::origin_of`], which follows the page's own module tree.
const SYNTAX: TypeSyntax = TypeSyntax::new(".")
    .with_generics('[', ']')
    .with_builtins(BUILTINS)
    .with_stdlib(STDLIB);

/// Where a member sits: a module's member, or a class's member and whether that class is an enum.
#[derive(Clone, Copy)]
enum MemberCx {
    /// A member of a module.
    Module,
    /// A member of a class.
    Class {
        /// Whether the class is an enum, so its plain attributes are enum cases.
        enum_class: bool,
    },
}

impl MemberCx {
    /// Whether the member sits in a class.
    fn in_class(self) -> bool {
        matches!(self, MemberCx::Class { .. })
    }

    /// Whether the member sits in an enum class.
    fn in_enum(self) -> bool {
        matches!(self, MemberCx::Class { enum_class: true })
    }
}

/// A name or dotted path, as the page writes it.
#[derive(Clone, Copy)]
struct Name<'a>(&'a str);

impl Name<'_> {
    /// The last segment of a dotted path, or the whole name when it has no dot.
    fn last(self) -> String {
        self.0.rsplit('.').next().unwrap_or(self.0).to_string()
    }

    /// A dunder name, `__name__`.
    fn is_dunder(self) -> bool {
        self.0.len() > 4 && self.0.starts_with("__") && self.0.ends_with("__")
    }

    /// An underscore-private name: a leading underscore that is not a dunder.
    fn is_private(self) -> bool {
        self.0.starts_with('_') && !self.is_dunder()
    }
}

/// An annotation as written: a quoted annotation is read without its quotes.
#[derive(Clone, Copy)]
struct Annotation<'a>(&'a str);

impl Annotation<'_> {
    /// Whether the text is one string literal, opened and closed by the same quote.
    fn is_quoted(self) -> bool {
        let t = self.0.trim();
        t.len() >= 2
            && (t.starts_with('\'') || t.starts_with('"'))
            && t.ends_with(t.chars().next().unwrap_or_default())
    }

    /// The annotation's text: a quoted one with its prefix, quotes and escapes read, otherwise the
    /// text trimmed.
    fn text(self) -> String {
        if !self.is_quoted() {
            return self.0.trim().to_string();
        }
        let t = self
            .0
            .trim()
            .trim_start_matches(['r', 'b', 'f', 'R', 'B', 'F', 'u', 'U']);
        ["\"\"\"", "'''", "\"", "'"]
            .into_iter()
            .find(|q| t.len() >= 2 * q.len() && t.starts_with(q) && t.ends_with(q))
            .map_or_else(
                || self.0.trim().to_string(),
                |q| {
                    t[q.len()..t.len() - q.len()]
                        .replace("\\n", "\n")
                        .replace("\\'", "'")
                        .replace("\\\"", "\"")
                },
            )
    }
}

/// A declared annotation, whose qualifier wrapper (`ClassVar[T]`, `Final[T]`, `TypeAlias`) is read
/// off to give the attribute's type, modifiers and alias flag.
struct Declared(Option<TypeRef>);

impl Declared {
    /// The type, the modifiers and whether the attribute is a type alias.
    fn split(self) -> (Option<TypeRef>, Vec<String>, bool) {
        let head = self.0.as_ref().map_or(String::new(), |t| {
            Name(t.text.split('[').next().unwrap_or("")).last()
        });
        match (head.as_str(), self.0) {
            ("ClassVar" | "Final" | "ReadOnly", Some(t)) => {
                let modifier = match head.as_str() {
                    "ClassVar" => "classvar",
                    "Final" => "final",
                    _ => "readonly",
                };
                let ty = match t.args.as_slice() {
                    [only] => Some(only.clone()),
                    _ => None,
                };
                (ty, vec![modifier.to_string()], false)
            }
            ("TypeAlias", declared) => (declared, vec![], true),
            (_, declared) => (declared, vec![], false),
        }
    }
}

/// The read-only state of one conversion: the analysed modules and every object by its dotted
/// path, with the names the snapshot declares.
pub(super) struct Converter<'a> {
    /// The top-level names of the analysed modules.
    roots: Vec<String>,
    /// Every object of the pages, keyed by its dotted path.
    index: BTreeMap<String, &'a Object>,
}

/// What the inherited-member walk carries from one base to the next: the symbols emitted so far,
/// the member names the class already has, and the bases already visited.
struct Walk {
    /// The symbols emitted so far, in emission order.
    out: Vec<Symbol>,
    /// The member names the class already has; a name here is never inherited.
    seen: BTreeSet<String>,
    /// The base classes already walked, by resolved path.
    visited: BTreeSet<String>,
}

impl<'a> Converter<'a> {
    /// The converter over the module objects of the pages.
    pub(super) fn new(roots: &'a BTreeMap<String, Object>) -> Self {
        let index: BTreeMap<String, &Object> = roots
            .iter()
            .flat_map(|(name, node)| node.indexed(name))
            .collect();
        Self {
            roots: roots.keys().cloned().collect(),
            index,
        }
    }

    /// The snapshot of the module objects. Every symbol records the fields the pages do not carry
    /// (`missing`) under `ext.htmlMissing`. The first symbol of each id is kept.
    pub(super) fn snapshot(&self, tool: &str, missing: &[&str]) -> Snapshot {
        let emitted = self
            .index
            .iter()
            .filter(|(path, _)| !path.contains('.'))
            .flat_map(|(path, node)| self.emit_module(path, node, None, true));
        let unique: BTreeMap<String, Symbol> = emitted
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|s| (s.id.clone(), s))
            .collect();
        let symbols = unique.into_values().map(|s| {
            Ext::new()
                .texts(
                    "htmlMissing",
                    missing.iter().map(|m| m.to_string()).collect(),
                )
                .apply(s)
        });
        SnapshotBuilder::new("python", self.package())
            .source(SourceInfo {
                tool: tool.into(),
                tool_version: None,
                format_version: None,
            })
            .symbols(symbols)
            .build()
    }

    /// The module a dotted path lies in: the path itself, or its nearest enclosing module.
    fn module_of(&self, path: &str) -> String {
        if self
            .index
            .get(path)
            .is_some_and(|n| matches!(n.item, Item::Module))
        {
            return path.to_string();
        }
        match path.rfind('.') {
            Some(i) => self.module_of(&path[..i]),
            None => path.to_string(),
        }
    }

    /// Resolves a dotted name used inside module `scope` to the path of that module's member.
    /// Imports are not on a page, so a name resolves only through the module's own members.
    fn resolve_name(&self, scope: &str, dotted: &str) -> Option<String> {
        let (first, rest) = dotted
            .split_once('.')
            .map_or((dotted, None), |(f, r)| (f, Some(r)));
        let module = self.index.get(scope)?;
        if !module.members.contains_key(first) {
            return None;
        }
        Some(match rest {
            Some(rest) => format!("{scope}.{first}.{rest}"),
            None => format!("{scope}.{first}"),
        })
    }

    /// The name of the analysed package: its root module when there is one root. Several roots
    /// name no single package, so the snapshot leaves the package empty.
    fn package(&self) -> &str {
        match self.roots.as_slice() {
            [only] => only,
            _ => "",
        }
    }

    /// Whether `root` is the root of an analysed module.
    fn is_own(&self, root: &str) -> bool {
        self.roots.iter().any(|r| r == root)
    }

    /// The origin of a dotted name used inside module `scope`, and its target when the pages hold
    /// the object. A name that does not resolve is read by the builtin and standard-library rules
    /// of [`SYNTAX`]; a dotted name from a dependency is unknown, not external.
    fn origin_of(&self, scope: &str, dotted: &str) -> (Origin, Option<String>) {
        let head = dotted.split('.').next().unwrap_or("");
        if let Some(path) = self.resolve_name(scope, dotted) {
            if self.index.contains_key(&path) {
                return (Origin::Internal, Some(path));
            }
            let root = path.split('.').next().unwrap_or("");
            return if self.is_own(root) {
                (Origin::Internal, None)
            } else if STDLIB.contains(&root) {
                (Origin::Builtin, None)
            } else {
                (Origin::External, None)
            };
        }
        if BUILTINS.contains(&dotted) {
            (Origin::Builtin, None)
        } else if self.is_own(head) {
            (Origin::Internal, None)
        } else if SYNTAX
            .parse(dotted, &Scope::default(), &Names::default())
            .origin
            == Origin::Builtin
        {
            (Origin::Builtin, None)
        } else {
            (Origin::Unknown, None)
        }
    }

    /// The type reference of an annotation, or none when the page gives no annotation.
    fn opt_type_ref(&self, scope: &str, text: Option<&str>) -> Option<TypeRef> {
        text.map(|t| self.type_ref(scope, t))
    }

    /// The type reference of an annotation as written: its text, its origin and whether it is
    /// nullable. A page gives no generic arguments for a type written as text.
    fn type_ref(&self, scope: &str, text: &str) -> TypeRef {
        let t = Annotation(text).text();
        let head: String = t
            .chars()
            .take_while(|c| c.is_alphanumeric() || ['_', '.'].contains(c))
            .collect();
        let names_type =
            !head.is_empty() && (head.len() == t.len() || t[head.len()..].starts_with('['));
        let (origin, target) = if names_type {
            self.origin_of(scope, &head)
        } else {
            (Origin::Unknown, None)
        };
        let nullable = (t == "None"
            || t.starts_with("Optional[")
            || t.contains("| None")
            || t.contains("None |"))
        .then_some(true);
        TypeRef {
            text: t,
            origin,
            target,
            args: vec![],
            nullable,
        }
    }

    /// The signature of a callable. The first parameter is dropped when it is the receiver of an
    /// instance method.
    fn signature(
        &self,
        scope: &str,
        parameters: &[Parameter],
        drop_first: bool,
        returns: Option<TypeRef>,
    ) -> Signature {
        let params = parameters
            .iter()
            .skip(usize::from(drop_first))
            .map(|p| {
                let kind = p.kind.param_kind();
                let optional = p.default.is_some()
                    || matches!(kind, ParamKind::Variadic | ParamKind::KeywordVariadic);
                Param {
                    name: p.name.clone(),
                    kind,
                    ty: self.opt_type_ref(scope, p.annotation.as_deref()),
                    optional,
                    default: p.default.clone(),
                }
            })
            .collect();
        Signature {
            params,
            returns,
            throws: vec![],
        }
    }

    /// Emits a module and its members, except the `__all__` object, which is kept on the module.
    fn emit_module(
        &self,
        path: &str,
        node: &Object,
        parent: Option<&str>,
        public: bool,
    ) -> Vec<Symbol> {
        let module = Symbol {
            parent: parent.map(String::from),
            ..node.symbol(path, Kind::Package, public)
        };
        let module = node.stash(module);
        let module = match node.members.get("__all__") {
            Some(all) => all.put_all(module),
            None => module,
        };
        let members = node
            .members
            .iter()
            .filter(|(n, _)| n.as_str() != "__all__")
            .flat_map(|(n, c)| {
                self.emit_member(
                    &format!("{path}.{n}"),
                    c,
                    path,
                    path,
                    public && !Name(n).is_private(),
                    MemberCx::Module,
                )
            });
        std::iter::once(module).chain(members).collect()
    }

    /// Emits one member as the symbols its kind gives.
    fn emit_member(
        &self,
        path: &str,
        node: &Object,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) -> Vec<Symbol> {
        match &node.item {
            Item::Module => self.emit_module(path, node, Some(parent), public),
            Item::Class { .. } => self.emit_class(path, node, parent, scope, public),
            Item::Function { .. } => {
                vec![node.stash(self.function_symbol(path, node, parent, scope, public, cx))]
            }
            Item::Attribute { .. } => {
                vec![node.stash(self.attribute_symbol(path, node, parent, scope, public, cx))]
            }
        }
    }

    /// The kind of a class, from the bases it names: a protocol, an enum, a struct-like or a plain
    /// class. A base that is an enum of the pages makes the class an enum too.
    fn class_kind(&self, node: &Object, scope: &str, depth: u32) -> Kind {
        node.item
            .bases()
            .iter()
            .find_map(|bt| self.base_kind(bt, scope, depth))
            .unwrap_or(Kind::Class)
    }

    /// The kind a base class gives the class, or none when the base does not decide it.
    fn base_kind(&self, bt: &str, scope: &str, depth: u32) -> Option<Kind> {
        let resolved = self
            .resolve_name(scope, bt)
            .unwrap_or_else(|| bt.to_string());
        match Name(&resolved).last().as_str() {
            "Protocol" => Some(Kind::Protocol),
            "Enum" | "IntEnum" | "StrEnum" | "Flag" | "IntFlag" | "ReprEnum" => Some(Kind::Enum),
            "NamedTuple" | "TypedDict" => Some(Kind::Struct),
            _ if depth >= 16 => None,
            _ => {
                let bn = self
                    .index
                    .get(&resolved)
                    .copied()
                    .filter(|bn| matches!(bn.item, Item::Class { .. }))?;
                let bscope = self.module_of(&resolved);
                (self.class_kind(bn, &bscope, depth + 1) == Kind::Enum).then_some(Kind::Enum)
            }
        }
    }

    /// Emits a class with its bases, its own members and the members it inherits from the bases
    /// that are classes on the pages.
    fn emit_class(
        &self,
        path: &str,
        node: &Object,
        parent: &str,
        scope: &str,
        public: bool,
    ) -> Vec<Symbol> {
        let kind = self.class_kind(node, scope, 0);
        let class = Symbol {
            modifiers: [("dataclass", "dataclass"), ("final", "final")]
                .into_iter()
                .filter(|(label, _)| node.has_label(label))
                .map(|(_, modifier)| modifier.to_string())
                .collect(),
            deprecated: node.deprecation(),
            supertypes: node
                .item
                .bases()
                .iter()
                .map(|b| Supertype {
                    relation: "extends".into(),
                    ty: self.type_ref(scope, b),
                })
                .collect(),
            parent: Some(parent.to_string()),
            ..node.symbol(path, kind, public)
        };
        let class = node.stash(node.put_labels(class));
        let cx = MemberCx::Class {
            enum_class: kind == Kind::Enum,
        };
        let members = node.members.iter().flat_map(|(n, c)| {
            self.emit_member(
                &format!("{path}.{n}"),
                c,
                path,
                scope,
                public && !Name(n).is_private(),
                cx,
            )
        });
        let walk = Walk {
            out: std::iter::once(class).chain(members).collect(),
            seen: node.members.keys().cloned().collect(),
            visited: BTreeSet::from([path.to_string()]),
        };
        self.inherit(path, node, scope, public, cx, walk, 0).out
    }

    /// Walks the bases of `node` depth first, in declaration order, emitting their inheritable
    /// members.
    #[allow(clippy::too_many_arguments)]
    fn inherit(
        &self,
        class_path: &str,
        node: &Object,
        scope: &str,
        public: bool,
        cx: MemberCx,
        walk: Walk,
        depth: u32,
    ) -> Walk {
        if depth > 16 {
            return walk;
        }
        node.item.bases().iter().fold(walk, |walk, bt| {
            self.inherit_from(class_path, scope, public, cx, bt, walk, depth)
        })
    }

    /// Emits the inheritable members of one base class that is on the pages and not yet visited,
    /// then walks the bases that base inherits from.
    #[allow(clippy::too_many_arguments)]
    fn inherit_from(
        &self,
        class_path: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
        bt: &str,
        walk: Walk,
        depth: u32,
    ) -> Walk {
        let Some(resolved) = self.resolve_name(scope, bt) else {
            return walk;
        };
        let Some(bn) = self.index.get(&resolved).copied() else {
            return walk;
        };
        if !matches!(bn.item, Item::Class { .. }) || walk.visited.contains(&resolved) {
            return walk;
        }
        let bscope = self.module_of(&resolved);
        let walk = Walk {
            visited: walk
                .visited
                .iter()
                .cloned()
                .chain(std::iter::once(resolved.clone()))
                .collect(),
            ..walk
        };
        let walk = bn.members.iter().fold(walk, |walk, (n, c)| {
            self.inherit_member(class_path, &bscope, public, cx, &resolved, n, c, walk)
        });
        self.inherit(class_path, bn, &bscope, public, cx, walk, depth + 1)
    }

    /// Emits one member of a base as the class's own, when the class does not have the name, the
    /// member is a public function or attribute, and it is not a private or dunder name other than
    /// `__init__`.
    #[allow(clippy::too_many_arguments)]
    fn inherit_member(
        &self,
        class_path: &str,
        bscope: &str,
        public: bool,
        cx: MemberCx,
        resolved: &str,
        n: &str,
        c: &Object,
        walk: Walk,
    ) -> Walk {
        let inheritable = matches!(c.item, Item::Function { .. } | Item::Attribute { .. });
        let name = Name(n);
        if walk.seen.contains(n)
            || !inheritable
            || name.is_private()
            || (name.is_dunder() && n != "__init__")
        {
            return walk;
        }
        let emitted = Inherited(&format!("{resolved}.{n}")).mark(self.emit_member(
            &format!("{class_path}.{n}"),
            c,
            class_path,
            bscope,
            public,
            cx,
        ));
        Walk {
            out: walk.out.into_iter().chain(emitted).collect(),
            seen: walk.seen.into_iter().chain([n.to_string()]).collect(),
            visited: walk.visited,
        }
    }

    /// Builds the symbol of one callable: its kind from its labels, its modifiers, its deprecation
    /// and, for a function, its signature. A property carries its annotation as its type instead.
    fn function_symbol(
        &self,
        path: &str,
        node: &Object,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) -> Symbol {
        let name = Name(path).last();
        let is_property = node.has_label("property");
        let kind = if is_property {
            Kind::Property
        } else if cx.in_class() && name == "__init__" {
            Kind::Constructor
        } else if cx.in_class() {
            Kind::Method
        } else {
            Kind::Function
        };
        let (parameters, returns): (&[Parameter], Option<&str>) = match &node.item {
            Item::Function {
                parameters,
                returns,
            } => (parameters, returns.as_deref()),
            _ => (&[], None),
        };
        let returns = self.opt_type_ref(scope, returns);
        let base = Symbol {
            modifiers: node.modifiers(),
            deprecated: node.deprecation(),
            parent: Some(parent.to_string()),
            ..node.symbol(path, kind, public)
        };
        let symbol = if is_property {
            Symbol {
                ty: returns,
                ..base
            }
        } else {
            let drop_first = cx.in_class() && !base.modifiers.iter().any(|m| m == "static");
            Symbol {
                signature: Some(self.signature(scope, parameters, drop_first, returns)),
                ..base
            }
        };
        node.put_labels(symbol)
    }

    /// Builds the symbol of an attribute, with its annotation, value and kind.
    fn attribute_symbol(
        &self,
        path: &str,
        node: &Object,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) -> Symbol {
        let (annotation, value) = match &node.item {
            Item::Attribute { annotation, value } => (annotation.as_deref(), value.as_deref()),
            _ => (None, None),
        };
        let name = Name(path).last();
        let (declared, modifiers, type_alias) =
            Declared(self.opt_type_ref(scope, annotation)).split();
        let upper = name.chars().any(|c| c.is_ascii_uppercase())
            && name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        let kind = if type_alias {
            Kind::TypeAlias
        } else if cx.in_enum() && !Name(&name).is_private() && node.has_label("class-attribute") {
            Kind::EnumCase
        } else if modifiers.iter().any(|m| m == "final") || upper {
            Kind::Constant
        } else if cx.in_class() {
            Kind::Field
        } else {
            Kind::Variable
        };
        let (ty, value_text) = if type_alias {
            (self.opt_type_ref(scope, value), None)
        } else {
            (declared, value.map(String::from))
        };
        // A dataclass field with a default is in the class body (class-attribute) and is also set
        // per instance, so it stays an instance field unless only the class holds it.
        let class_level = cx.in_class()
            && !cx.in_enum()
            && node.has_label("class-attribute")
            && !node.has_label("instance-attribute");
        let modifiers = modifiers
            .into_iter()
            .chain(class_level.then(|| "static".to_string()))
            .chain(node.has_label("frozen").then(|| "readonly".to_string()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let symbol = Symbol {
            ty,
            modifiers,
            value: value_text,
            deprecated: node.deprecation(),
            parent: Some(parent.to_string()),
            ..node.symbol(path, kind, public)
        };
        node.put_labels(symbol)
    }
}

impl Object {
    /// This object and every object nested in it, each by its dotted path, in document order.
    fn indexed(&self, path: &str) -> Vec<(String, &Object)> {
        std::iter::once((path.to_string(), self))
            .chain(
                self.members
                    .iter()
                    .flat_map(|(n, c)| c.indexed(&format!("{path}.{n}"))),
            )
            .collect()
    }

    /// The symbol every object starts from: its id, name, visibility, internal flag, docstring
    /// and location, with `location.derived` set when the location's file is derived.
    fn symbol(&self, path: &str, kind: Kind, public: bool) -> Symbol {
        let name = Name(path).last();
        let symbol = Symbol {
            visibility: if public {
                Visibility::Public
            } else {
                Visibility::Private
            },
            internal: Name(&name).is_private(),
            docs: self.docs.clone(),
            location: self.place.as_ref().map(Place::location),
            ..Symbol::new(path, kind, name)
        };
        let derived = self.place.as_ref().is_some_and(Place::derived);
        Ext::new()
            .flag("location.derived", derived)
            .flag("reexport", self.reexport)
            .flag("typeddict.not_total", self.has_label(NOT_TOTAL))
            .apply(symbol)
    }

    /// The modifier words the labels name, sorted and without repeats. A property with no
    /// `writable` label has no setter, so it is read-only.
    fn modifiers(&self) -> Vec<String> {
        // A property with no setter is read-only.
        let readonly = (self.has_label("property") && !self.has_label("writable"))
            .then(|| "readonly".to_string());
        [
            ("async", "async"),
            ("classmethod", "classmethod"),
            ("staticmethod", "static"),
            ("abstractmethod", "abstract"),
            ("final", "final"),
        ]
        .into_iter()
        .filter(|(label, _)| self.has_label(label))
        .map(|(_, modifier)| modifier.to_string())
        .chain(
            self.labels
                .iter()
                .filter_map(|label| label.strip_prefix("overload:"))
                .map(|text| format!("overload {text}")),
        )
        .chain(readonly)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
    }

    /// Reads the deprecation the Sphinx `.. deprecated::` directive in the docstring declares.
    /// Decorators are not on the page, so `@deprecated(...)` cannot be read.
    fn deprecation(&self) -> Option<Deprecation> {
        /// The directive that opens a deprecation note in a docstring.
        const DIRECTIVE: &str = ".. deprecated::";
        let lines: Vec<&str> = self.docs.as_deref()?.lines().collect();
        let (at, since) = lines.iter().enumerate().find_map(|(i, l)| {
            l.trim()
                .strip_prefix(DIRECTIVE)
                .map(|since| (i, since.trim()))
        })?;
        let msg: Vec<&str> = lines[at + 1..]
            .iter()
            .take_while(|l| !l.trim().is_empty())
            .map(|l| l.trim())
            .collect();
        Some(Deprecation {
            message: (!msg.is_empty()).then(|| msg.join(" ")),
            since: (!since.is_empty()).then(|| since.to_string()),
            for_removal: false,
        })
    }
}

impl ArgKind {
    /// The parameter kind the model names for this rendered kind. An unknown kind takes the
    /// model's `Block`: the IR stores no normalised kind for it, and the Python rules read the
    /// stored word `block` as unknown.
    fn param_kind(self) -> ParamKind {
        match self {
            Self::PositionalOrKeyword => ParamKind::Positional,
            Self::PositionalOnly => ParamKind::PositionalOnly,
            Self::KeywordOnly => ParamKind::KeywordOnly,
            Self::VariadicPositional => ParamKind::Variadic,
            Self::VariadicKeyword => ParamKind::KeywordVariadic,
            Self::Unknown => ParamKind::Block,
        }
    }
}
