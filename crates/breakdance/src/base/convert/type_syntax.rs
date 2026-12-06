//! The type-text rules of one language, and the parse of a type text into a
//! [`TypeRef`](crate::model::TypeRef) that those rules give.
//!
//! A language states its rules once as a constant, with [`TypeSyntax::new`] and the `with_*`
//! methods: the separator of qualified names, the generic brackets, the array syntax, the nullable
//! marker, and the builtin and standard-library names. [`TypeSyntax::parse`] then reads any type
//! text in that syntax: generic arguments, arrays, nullability, and the origin of each name, with
//! its target when the snapshot declares it.
//!
//! Every option beyond the basics is opt-in. With none set, an array is read as a builtin container
//! whose single argument is its element. Java opts into [`ArrayOrigin::Element`] instead, so an
//! array takes the origin of its element.
//!
//! Migration, per language, replaces:
//! - `java/convert.rs`: `parse_type`, `parse_inner` and `origin_of`, with `split_top` and the
//!   `Names` lookup they use. Java sets [`ArrayOrigin::Element`], [`TypeSyntax::with_wildcards`],
//!   [`TypeSyntax::with_builtins_first`] and the `java.` and `jdk.` roots.
//! - `dotnet/convert.rs`: `Ctx::parse` and `Ctx::origin`. The CLR `` `N `` arity suffix is read
//!   by [`TypeSyntax::with_arity_suffix`], a trailing `*` by [`TypeSyntax::with_pointer`], and the
//!   `[,]` ranks by [`TypeSyntax::with_rank_arrays`], a generic name is looked up with its arity
//!   by [`TypeSyntax::with_arity_lookup`], and [`TypeSyntax::with_own_first`] keeps an assembly
//!   named under `System.` its own.
//! - `dart/types.rs`: `Names::type_ref`, `split_top` and the `TYPE_BRACKETS` constant. Dart sets
//!   [`TypeSyntax::with_unmarked_nullable`] and matches bare names with [`Names::with_bare_names`].
//! - `php/types.rs`: `Ctx::origin`, `TypeExpr::parse` and `depth_parts`. PHP sets
//!   [`TypeSyntax::with_case_insensitive`], an origin hook for namespace candidates, and an
//!   argument hook so that a union parses inside generics. The union split stays in the language
//!   and uses [`TypeSyntax::split_top`].
//! - `ruby/convert.rs`: `Ctx::ty`, `Ctx::split_args` and `Ctx::base_origin`. Ruby uses an origin
//!   hook for the leading `::` and a nullable hook for `nil`; unions stay in the language.
//! - `python/convert.rs`: `Ctx::type_ref` and `Ctx::origin_of`. Python sets a nullable hook for
//!   `| None`; the language resolves a dotted module path before it calls `parse`.
//! - `go/convert.rs`: `type_ref`, `named_type` and `classify`. Go sets
//!   [`TypeSyntax::with_array_prefix`] with [`Whitespace::Trim`], since it writes its array as a
//!   prefix.
//! - `typescript/convert.rs`: [`TypeSyntax::with_text_arguments`], since its type reference keeps
//!   generic arguments as text only.
//! - `swift/types.rs`: [`TypeSyntax::with_arrows`], so a function type in a generic argument
//!   keeps its `->`, with an origin hook for its names and an argument hook for its `[T]` forms.

use super::names::Names;
use super::scope::Scope;
use crate::base::html::{Brackets, collapse_whitespace};
use crate::model::{Origin, TypeRef};

/// A hook that decides the origin and target of a base name before the built-in rules run. A
/// `Some` result wins; `None` falls through to the built-in order.
pub type OriginHook = fn(&str, &Scope, &Names) -> Option<(Origin, Option<String>)>;

/// A hook that decides the nullability of a whole type text from the text. `None` falls through to
/// the nullable marker. Python reads `| None` and Ruby reads `nil` this way.
pub type NullableHook = fn(&str) -> Option<bool>;

/// A hook that parses one generic argument. It receives the syntax so it can call back into
/// [`TypeSyntax::parse`] or [`TypeSyntax::split_top`]. PHP uses it so a union parses in a generic.
pub type ArgumentHook = fn(&TypeSyntax, &str, &Scope, &Names) -> TypeRef;

/// How whitespace in a type text is normalised before it is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whitespace {
    /// Every run of whitespace becomes one space. This is the default, and Java and Dart use it.
    Collapse,
    /// Only the ends are trimmed and the inner whitespace is kept. Go uses this.
    Trim,
}

/// The origin an array or other element container takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrayOrigin {
    /// The container is a builtin, with its element as its single argument. This is the default.
    Builtin,
    /// The container takes the origin, target and arguments of its element. Java uses this.
    Element,
}

/// The type-text rules of one language. Built from a constant with [`TypeSyntax::new`] and the
/// `with_*` methods, so each language's syntax reads as a single expression. It is not compared
/// for equality, since its hooks are function pointers, and comparing those is not meaningful.
#[derive(Debug, Clone, Copy)]
pub struct TypeSyntax {
    /// The separator between the parts of a qualified name, such as `.`, `::` or `\`.
    separator: &'static str,
    /// The character that opens a generic argument list.
    generic_open: char,
    /// The character that closes a generic argument list.
    generic_close: char,
    /// The suffix that makes a type an array of its element, such as `[]`; empty for none.
    array_suffix: &'static str,
    /// The prefix that makes a type an array of its element, such as `[]` in Go; empty for none.
    array_prefix: &'static str,
    /// The origin an array takes, from [`ArrayOrigin`].
    array_origin: ArrayOrigin,
    /// The trailing marker that makes a type a pointer to its element, such as `*` in .NET.
    pointer: Option<char>,
    /// Whether a trailing `[,]`, `[,,]` and so on makes a type an array of its element, for .NET.
    rank_arrays: bool,
    /// The prefixes that mark a wildcard, such as `? extends `; empty for none.
    wildcards: &'static [&'static str],
    /// The marker written before a nullable type, such as `?` in PHP; `None` for none.
    nullable_prefix: Option<char>,
    /// The marker written after a nullable type, such as `?` in Dart; `None` for none.
    nullable_suffix: Option<char>,
    /// The hook that decides nullability from the text, from [`NullableHook`].
    nullable_hook: Option<NullableHook>,
    /// Whether an unmarked type is not nullable, `Some(false)`, rather than unknown, `None`.
    unmarked_nullable: bool,
    /// How whitespace is normalised, from [`Whitespace`].
    whitespace: Whitespace,
    /// Whether builtin names are checked before declared names. Java needs this for `java.` names.
    builtins_first: bool,
    /// Whether builtin and standard-library names match regardless of ASCII case. PHP needs this.
    case_insensitive: bool,
    /// Whether a trailing `` `N `` arity suffix is stripped from a base name before lookup. The
    /// CLR writes its generic arity this way.
    arity_suffix: bool,
    /// Whether a generic base name is looked up with its argument count appended as `` `N ``, the
    /// way the CLR spells the name of a generic type.
    arity_lookup: bool,
    /// Whether a name of the analysed package is placed before the builtin names are checked.
    own_first: bool,
    /// The hook that decides the origin of a base name first, from [`OriginHook`].
    origin_hook: Option<OriginHook>,
    /// The hook that parses each generic argument, from [`ArgumentHook`].
    argument_hook: Option<ArgumentHook>,
    /// Whether generic arguments are left as text, with no arguments filled. TypeScript uses this.
    text_arguments: bool,
    /// The arrow heads whose `>` closes no generic bracket, such as `->`; empty for none.
    arrows: &'static [&'static str],
    /// Whole names that are language builtins, such as `int` or `string`.
    builtins: &'static [&'static str],
    /// The first part of each qualified name that belongs to the standard library, such as `java`.
    stdlib: &'static [&'static str],
}

impl TypeSyntax {
    /// A syntax with the given qualified-name separator, angle-bracket generics, and no array,
    /// nullable marker, builtin or standard-library names. Add those with the `with_*` methods.
    pub const fn new(separator: &'static str) -> Self {
        Self {
            separator,
            generic_open: '<',
            generic_close: '>',
            array_suffix: "",
            array_prefix: "",
            array_origin: ArrayOrigin::Builtin,
            pointer: None,
            rank_arrays: false,
            wildcards: &[],
            nullable_prefix: None,
            nullable_suffix: None,
            nullable_hook: None,
            unmarked_nullable: false,
            whitespace: Whitespace::Collapse,
            builtins_first: false,
            case_insensitive: false,
            arity_suffix: false,
            arity_lookup: false,
            own_first: false,
            origin_hook: None,
            argument_hook: None,
            text_arguments: false,
            arrows: &[],
            builtins: &[],
            stdlib: &[],
        }
    }

    /// This syntax with other characters for the generic argument list, such as `[` and `]`.
    pub const fn with_generics(self, open: char, close: char) -> Self {
        Self {
            generic_open: open,
            generic_close: close,
            ..self
        }
    }

    /// This syntax with an array suffix, such as `[]`.
    pub const fn with_array(self, suffix: &'static str) -> Self {
        Self {
            array_suffix: suffix,
            ..self
        }
    }

    /// This syntax with an array prefix, such as `[]` in `[]T`, as Go writes its arrays.
    pub const fn with_array_prefix(self, prefix: &'static str) -> Self {
        Self {
            array_prefix: prefix,
            ..self
        }
    }

    /// This syntax with the origin an array takes: a builtin, or its element's origin. Java uses
    /// [`ArrayOrigin::Element`].
    pub const fn with_array_origin(self, origin: ArrayOrigin) -> Self {
        Self {
            array_origin: origin,
            ..self
        }
    }

    /// This syntax with a trailing pointer marker, such as `*` in .NET, which makes a type a
    /// pointer to its element.
    pub const fn with_pointer(self, marker: char) -> Self {
        Self {
            pointer: Some(marker),
            ..self
        }
    }

    /// This syntax with rank arrays: a trailing `[,]`, `[,,]` and so on makes a type an array of
    /// its element. .NET uses this for its multi-dimensional arrays.
    pub const fn with_rank_arrays(self) -> Self {
        Self {
            rank_arrays: true,
            ..self
        }
    }

    /// This syntax with the prefixes that mark a wildcard, such as `? extends ` and `? super `.
    /// A wildcard is stripped of its prefix and takes the origin of its bound. A bare `?` is left
    /// as it is. Java uses this.
    pub const fn with_wildcards(self, prefixes: &'static [&'static str]) -> Self {
        Self {
            wildcards: prefixes,
            ..self
        }
    }

    /// This syntax with a nullable marker written before the type, such as `?`.
    pub const fn with_nullable_prefix(self, marker: char) -> Self {
        Self {
            nullable_prefix: Some(marker),
            ..self
        }
    }

    /// This syntax with a nullable marker written after the type, such as `?`.
    pub const fn with_nullable_suffix(self, marker: char) -> Self {
        Self {
            nullable_suffix: Some(marker),
            ..self
        }
    }

    /// This syntax with a hook that decides nullability from the text. Python reads `| None` and
    /// Ruby reads `nil` this way. The hook decides the flag only; the text is read as written.
    pub const fn with_nullable(self, hook: NullableHook) -> Self {
        Self {
            nullable_hook: Some(hook),
            ..self
        }
    }

    /// This syntax where an unmarked type is not nullable, `Some(false)`, rather than unknown.
    /// Dart uses this, since every Dart type is either marked nullable or not.
    pub const fn with_unmarked_nullable(self) -> Self {
        Self {
            unmarked_nullable: true,
            ..self
        }
    }

    /// This syntax with the given whitespace mode. Go uses [`Whitespace::Trim`].
    pub const fn with_whitespace(self, mode: Whitespace) -> Self {
        Self {
            whitespace: mode,
            ..self
        }
    }

    /// This syntax with the builtin names checked before the declared names. Java needs this so
    /// that its `java.` and `jdk.` names are builtins even when the snapshot declares them.
    pub const fn with_builtins_first(self) -> Self {
        Self {
            builtins_first: true,
            ..self
        }
    }

    /// This syntax where builtin and standard-library names match regardless of ASCII case. PHP
    /// needs this, since its type names are case-insensitive.
    pub const fn with_case_insensitive(self) -> Self {
        Self {
            case_insensitive: true,
            ..self
        }
    }

    /// This syntax with a trailing `` `N `` arity suffix stripped from a base name before it is
    /// looked up. The CLR writes its generic arity this way, as in ``List`1``.
    pub const fn with_arity_suffix(self) -> Self {
        Self {
            arity_suffix: true,
            ..self
        }
    }

    /// This syntax where a generic base name is looked up with its argument count appended as
    /// `` `N ``, so `Box<int>` is looked up as ``Box`1``, the way the CLR names a generic type.
    pub const fn with_arity_lookup(self) -> Self {
        Self {
            arity_lookup: true,
            ..self
        }
    }

    /// This syntax where a name under the analysed package is internal even when it also lies
    /// under a standard-library root. .NET needs this for an assembly named under `System.`.
    pub const fn with_own_first(self) -> Self {
        Self {
            own_first: true,
            ..self
        }
    }

    /// This syntax with a hook that decides the origin of a base name before the built-in rules.
    /// PHP uses it for namespace candidates, and Ruby uses it for the leading `::`.
    pub const fn with_origin(self, hook: OriginHook) -> Self {
        Self {
            origin_hook: Some(hook),
            ..self
        }
    }

    /// This syntax with a hook that parses each generic argument. PHP uses it so that a union
    /// parses inside a generic argument.
    pub const fn with_argument(self, hook: ArgumentHook) -> Self {
        Self {
            argument_hook: Some(hook),
            ..self
        }
    }

    /// This syntax that leaves generic arguments as plain text, with no arguments filled. The base
    /// name is still resolved. TypeScript uses this, since its type reference is text only.
    pub const fn with_text_arguments(self) -> Self {
        Self {
            text_arguments: true,
            ..self
        }
    }

    /// This syntax with arrow heads, such as `->`, whose `>` closes no generic bracket when the
    /// generic arguments are split. Swift uses this, so `Result<(Int) -> Void, Error>` has two
    /// arguments.
    pub const fn with_arrows(self, arrows: &'static [&'static str]) -> Self {
        Self { arrows, ..self }
    }

    /// This syntax with the whole names the language treats as builtins.
    pub const fn with_builtins(self, names: &'static [&'static str]) -> Self {
        Self {
            builtins: names,
            ..self
        }
    }

    /// This syntax with the first parts of the qualified names that are standard library.
    pub const fn with_stdlib(self, roots: &'static [&'static str]) -> Self {
        Self {
            stdlib: roots,
            ..self
        }
    }

    /// The parts of a text split at each `sep` outside every bracket (`<>`, `()`, `[]` and `{}`),
    /// each trimmed. Empty parts are kept, so `a||b` has three parts. The `>` of an arrow the
    /// syntax names closes nothing.
    pub fn split_top<'a>(&self, text: &'a str, sep: char) -> Vec<&'a str> {
        Brackets {
            quotes: &[],
            ..Brackets::with_angles(self.arrows)
        }
        .split_top(text, sep)
        .into_iter()
        .map(str::trim)
        .collect()
    }

    /// Parses a type text as written into a type reference. The text is kept, normalised by the
    /// syntax's [`Whitespace`] mode. Nullability comes from the nullable hook when it answers,
    /// otherwise from the marker: `Some(true)` when the text carries it. An unmarked type is
    /// `None`, or `Some(false)` when the syntax says so.
    pub fn parse(&self, text: &str, scope: &Scope, names: &Names) -> TypeRef {
        let text = match self.whitespace {
            Whitespace::Collapse => collapse_whitespace(text),
            Whitespace::Trim => text.trim().to_string(),
        };
        let (core, marked) = self.strip_nullable(&text);
        let nullable = self.nullable_of(&text, marked);
        let reference = self.body(core, scope, names);
        TypeRef {
            text,
            nullable,
            ..reference
        }
    }

    /// The nullability of a type text: the hook's answer when it gives one, otherwise the marker's
    /// `Some(true)`, otherwise `Some(false)` when unmarked types are not nullable, and otherwise
    /// `None`.
    fn nullable_of(&self, text: &str, marked: Option<bool>) -> Option<bool> {
        match self.nullable_hook.and_then(|hook| hook(text)) {
            Some(answer) => Some(answer),
            None => marked.or(self.unmarked_nullable.then_some(false)),
        }
    }

    /// The type reference of a type text without its nullable marker: a wildcard of its bound, an
    /// array of its element, or a name with its generic arguments and origin.
    fn body(&self, core: &str, scope: &Scope, names: &Names) -> TypeRef {
        if let Some(bound) = self.wildcard_bound(core) {
            let arg = self.parse(bound, scope, names);
            return TypeRef {
                origin: arg.origin,
                args: vec![arg],
                ..TypeRef::text(core)
            };
        }
        match self.element_of(core) {
            Some(element) => {
                let arg = self.parse(element, scope, names);
                match self.array_origin {
                    ArrayOrigin::Builtin => TypeRef {
                        origin: Origin::Builtin,
                        args: vec![arg],
                        ..TypeRef::text(core)
                    },
                    ArrayOrigin::Element => TypeRef {
                        origin: arg.origin,
                        target: arg.target,
                        args: arg.args,
                        ..TypeRef::text(core)
                    },
                }
            }
            None => {
                let (base, args) = self.split_generic(core);
                let key = if self.arity_lookup && !args.is_empty() {
                    format!("{base}`{}", args.len())
                } else {
                    base.to_string()
                };
                let (origin, target) = self.origin(&key, scope, names);
                let args = if self.text_arguments {
                    vec![]
                } else {
                    args.iter()
                        .map(|arg| self.parse_argument(arg, scope, names))
                        .collect()
                };
                TypeRef {
                    origin,
                    target,
                    args,
                    ..TypeRef::text(core)
                }
            }
        }
    }

    /// The bound of a wildcard: the text after the first wildcard prefix it starts with, or `None`
    /// when it starts with none.
    fn wildcard_bound<'a>(&self, core: &'a str) -> Option<&'a str> {
        self.wildcards
            .iter()
            .find_map(|prefix| core.strip_prefix(prefix))
    }

    /// One generic argument, parsed by the argument hook when there is one, otherwise by
    /// [`TypeSyntax::parse`].
    fn parse_argument(&self, arg: &str, scope: &Scope, names: &Names) -> TypeRef {
        match self.argument_hook {
            Some(hook) => hook(self, arg, scope, names),
            None => self.parse(arg, scope, names),
        }
    }

    /// The text with its nullable marker removed, and whether it carried one.
    fn strip_nullable<'a>(&self, text: &'a str) -> (&'a str, Option<bool>) {
        let stripped = self
            .nullable_prefix
            .and_then(|marker| text.strip_prefix(marker))
            .or_else(|| {
                self.nullable_suffix
                    .and_then(|marker| text.strip_suffix(marker))
                    .map(str::trim_end)
            });
        match stripped {
            Some(core) => (core.trim(), Some(true)),
            None => (text, None),
        }
    }

    /// The element of an array-like type: an array written with the syntax's prefix or suffix, a
    /// pointer, or a rank array. `None` when the text is none of these.
    fn element_of<'a>(&self, core: &'a str) -> Option<&'a str> {
        let suffixed = if self.array_suffix.is_empty() {
            None
        } else {
            core.strip_suffix(self.array_suffix)
        };
        suffixed
            .or_else(|| self.pointer.and_then(|marker| core.strip_suffix(marker)))
            .or_else(|| self.rank_element(core))
            .or_else(|| {
                if self.array_prefix.is_empty() {
                    None
                } else {
                    core.strip_prefix(self.array_prefix)
                }
            })
    }

    /// The element of a rank array such as `int[,]`: the text before its `[`, when the brackets
    /// hold one or more commas. `None` for any other text, and when rank arrays are off.
    fn rank_element<'a>(&self, core: &'a str) -> Option<&'a str> {
        if !self.rank_arrays {
            return None;
        }
        let inner = core.strip_suffix(']')?;
        let open = inner.rfind('[')?;
        let commas = &inner[open + 1..];
        if !commas.is_empty() && commas.chars().all(|c| c == ',') {
            Some(&inner[..open])
        } else {
            None
        }
    }

    /// The base name and the generic argument texts of a type text. A text with no generic list is
    /// its own base.
    fn split_generic<'a>(&self, core: &'a str) -> (&'a str, Vec<&'a str>) {
        match core.find(self.generic_open) {
            Some(open) if open > 0 && core.ends_with(self.generic_close) => {
                let after_open = &core[open + self.generic_open.len_utf8()..];
                let inner = &after_open[..after_open.len() - self.generic_close.len_utf8()];
                (&core[..open], self.split_top(inner, ','))
            }
            _ => (core, vec![]),
        }
    }

    /// The origin of a base name, and its target when the snapshot declares it. The origin hook
    /// goes first and wins when it answers; otherwise the built-in rules apply.
    fn origin(&self, base: &str, scope: &Scope, names: &Names) -> (Origin, Option<String>) {
        match self.origin_hook.and_then(|hook| hook(base, scope, names)) {
            Some(found) => found,
            None => self.origin_by_rules(base, scope, names),
        }
    }

    /// The origin of a base name by the built-in rules, tried in order: a type parameter in scope,
    /// a builtin when builtins come first, a type the snapshot declares, a builtin, a name of the
    /// analysed package that the snapshot does not list, a qualified name from a dependency, and
    /// otherwise an unknown bare name. With the package first, a name of the analysed package is
    /// placed before the builtins are.
    fn origin_by_rules(
        &self,
        base: &str,
        scope: &Scope,
        names: &Names,
    ) -> (Origin, Option<String>) {
        let base = self.unarity(base);
        let builtin = self.is_builtin(base);
        let declared = names.declared_id(base, self.separator);
        if scope.contains(base) {
            (Origin::TypeParam, None)
        } else if builtin && self.builtins_first {
            (Origin::Builtin, None)
        } else if let Some(id) = declared {
            (Origin::Internal, Some(id))
        } else if builtin && !self.own_first {
            (Origin::Builtin, None)
        } else if names.is_own(base, self.separator) {
            (Origin::Internal, None)
        } else if builtin {
            (Origin::Builtin, None)
        } else if base.contains(self.separator) {
            (Origin::External, None)
        } else {
            (Origin::Unknown, None)
        }
    }

    /// The base name without its trailing `` `N `` arity suffix when the syntax strips one, and
    /// unchanged otherwise or when the text does not end in a backtick and digits.
    fn unarity<'a>(&self, base: &'a str) -> &'a str {
        if !self.arity_suffix {
            return base;
        }
        match base.rfind('`') {
            Some(at)
                if at + 1 < base.len() && base[at + 1..].chars().all(|c| c.is_ascii_digit()) =>
            {
                &base[..at]
            }
            _ => base,
        }
    }

    /// Whether two names are the same under this syntax's case rule.
    fn same(&self, a: &str, b: &str) -> bool {
        if self.case_insensitive {
            a.eq_ignore_ascii_case(b)
        } else {
            a == b
        }
    }

    /// Whether a base name is a builtin: a listed name, or a name under a standard-library root.
    fn is_builtin(&self, base: &str) -> bool {
        let root = base.split(self.separator).next().unwrap_or(base);
        self.builtins.iter().any(|name| self.same(name, base))
            || self.stdlib.iter().any(|name| self.same(name, root))
    }
}

#[cfg(test)]
#[path = "type_syntax.test.rs"]
mod tests;
