//! PHP type text read into type references. A union, an intersection, a `?` marker, a `(...)`
//! group, a `[]` array and a `Name<...>` generic are read in turn; a name then resolves against
//! the classes the input declares, in any case, and is otherwise a pseudo-type, a standard
//! library class, a name of the package or of another one, or unknown.

use crate::base::convert::{Names, Scope};
use crate::base::html::{Brackets, collapse_whitespace};
use crate::model::{Origin, TypeRef};
use std::collections::BTreeMap;

/// Reads type text against the classes the input declares and the package they share.
pub(crate) struct Types {
    /// The declared class names by their lower-case form, since PHP names ignore case.
    classes: BTreeMap<String, String>,
    /// The package: the longest namespace every declared class shares.
    names: Names,
}

impl Types {
    /// Every bracket nests and no quote opens a literal, since a type text holds no strings.
    pub(crate) const BRACKETS: Brackets = Brackets {
        pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')],
        quotes: &[],
        arrows: &[],
    };

    /// The pseudo-types of PHP types and docblocks, read as builtin in any case.
    const PSEUDO: &str = "int integer string bool boolean float double array mixed void null \
        never object callable iterable self static parent false true resource scalar numeric list \
        non-empty-array non-empty-list class-string callable-string positive-int negative-int \
        non-empty-string numeric-string array-key int-mask key-of value-of literal-string \
        truthy-string $this";

    /// Standard library classes, read as builtin when the input declares none of the name.
    const STDLIB: &str = "ArrayAccess ArrayIterator ArrayObject BackedEnum Closure Countable \
        DateInterval DateTime DateTimeImmutable DateTimeInterface DateTimeZone Error Exception \
        Generator InvalidArgumentException Iterator IteratorAggregate JsonException \
        JsonSerializable LengthException LogicException OutOfBoundsException OutOfRangeException \
        OverflowException RangeException RuntimeException SplFileObject SplObjectStorage \
        Stringable Throwable Traversable TypeError UnderflowException UnexpectedValueException \
        UnitEnum ValueError WeakMap BadFunctionCallException BadMethodCallException \
        DomainException stdClass";

    /// The type reader of the declared class names. The package is the longest run of leading
    /// namespace parts that every name shares. A class is targeted by its lowercase name, the id
    /// the snapshot gives it, since PHP reads class names without case.
    pub(crate) fn new(classes: &[String]) -> Self {
        let spaces = classes
            .iter()
            .map(|name| Self::namespace(name).split('\\').collect());
        let shared = spaces.reduce(|common: Vec<&str>, parts: Vec<&str>| {
            let pairs = common.into_iter().zip(parts).take_while(|(a, b)| a == b);
            pairs.map(|(a, _)| a).collect()
        });
        let names = Names::new(&shared.unwrap_or_default().join("\\"));
        let lower = classes
            .iter()
            .map(|n| (n.to_ascii_lowercase(), n.to_ascii_lowercase()));
        let classes = lower.collect();
        Self { classes, names }
    }

    /// The package, empty when the classes share no namespace.
    pub(crate) fn package(&self) -> &str {
        self.names.package()
    }

    /// The namespace of a qualified name, empty at the top level.
    pub(crate) fn namespace(name: &str) -> &str {
        name.rsplit_once('\\').map_or("", |(ns, _)| ns)
    }

    /// The last part of a qualified name.
    pub(crate) fn short(name: &str) -> &str {
        name.rsplit('\\').next().unwrap_or(name)
    }

    /// The parts of a text split at each top-level `sep`, trimmed, with empty parts kept.
    pub(crate) fn split(text: &str, sep: char) -> Vec<String> {
        Self::BRACKETS.split_trimmed(text, sep, true)
    }

    /// The reference of a type text written in the namespace `ns`, or fully qualified when `ns`
    /// is none, with each reference to a type parameter in `scope` marked. `nullable` overrides
    /// the flag the text gives: a `?` marker or a `null` member of a union.
    pub(crate) fn parse(
        &self,
        text: &str,
        ns: Option<&str>,
        nullable: Option<bool>,
        scope: &Scope,
    ) -> TypeRef {
        let parsed = self.expr(&collapse_whitespace(text), ns);
        let null = |part: &String| part.eq_ignore_ascii_case("null");
        let marked =
            || parsed.text.starts_with('?') || Self::split(&parsed.text, '|').iter().any(null);
        let nullable = nullable.or(parsed.nullable).or_else(|| Some(marked()));
        scope.mark(TypeRef { nullable, ..parsed })
    }

    /// The reference of one type expression: a union or an intersection of its members, a `?`
    /// marked type, a group, an array of its element, or a name with its generic arguments.
    fn expr(&self, text: &str, ns: Option<&str>) -> TypeRef {
        let text = text.trim();
        let composite = ['|', '&'].map(|sep| Self::split(text, sep));
        if let Some(parts) = composite.into_iter().find(|parts| parts.len() > 1) {
            return TypeRef {
                args: parts.iter().map(|p| self.expr(p, ns)).collect(),
                ..TypeRef::text(text)
            };
        }
        if let Some(rest) = text.strip_prefix('?') {
            return TypeRef {
                text: text.to_string(),
                nullable: Some(true),
                ..self.expr(rest, ns)
            };
        }
        if text.starts_with('(') && text.ends_with(')') {
            return self.expr(&text[1..text.len() - 1], ns);
        }
        if let Some(element) = text.strip_suffix("[]") {
            return TypeRef {
                origin: Origin::Builtin,
                args: vec![self.expr(element, ns)],
                ..TypeRef::text(text)
            };
        }
        let (base, args) = match text.find('<') {
            Some(at) if text.ends_with('>') => {
                (&text[..at], Self::split(&text[at + 1..text.len() - 1], ','))
            }
            _ => (text, vec![]),
        };
        let (origin, target) = self.origin(base, ns);
        TypeRef {
            origin,
            target,
            args: args.iter().map(|arg| self.expr(arg, ns)).collect(),
            ..TypeRef::text(text)
        }
    }

    /// Where a name comes from: a pseudo-type, a declared class (written relative to `ns` or
    /// absolute), a standard library class, a name of the package, another package, or unknown
    /// when a relative short name cannot be placed. A name with no `ns` is fully qualified.
    fn origin(&self, name: &str, ns: Option<&str>) -> (Origin, Option<String>) {
        let bare = name.trim_start_matches('\\');
        let global = ns.is_none() || name.starts_with('\\');
        let relative = ns.filter(|ns| !global && !ns.is_empty());
        let candidates = relative.map(|ns| format!("{ns}\\{bare}")).into_iter();
        let candidates = candidates.chain([bare.to_string()]);
        let declared = candidates
            .into_iter()
            .find_map(|c| self.classes.get(&c.to_ascii_lowercase()));
        let listed = |list: &str| {
            list.split_whitespace()
                .any(|w| w.eq_ignore_ascii_case(bare))
        };
        let qualified = bare.contains('\\');
        if listed(Self::PSEUDO) {
            (Origin::Builtin, None)
        } else if let Some(target) = declared {
            (Origin::Internal, Some(target.clone()))
        } else if listed(Self::STDLIB) && (global || !qualified) || !qualified && global {
            (Origin::Builtin, None)
        } else if !qualified {
            (Origin::Unknown, None)
        } else if self.names.is_own(bare, "\\") {
            (Origin::Internal, None)
        } else {
            (Origin::External, None)
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "types.test.rs"]
mod tests;
