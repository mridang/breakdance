//! .NET type names in their three spellings: the C# text a page shows (`List<int?>`), the DocFX
//! uid it resolves to (``System.Collections.Generic.List{System.Int32}``), and the CLR text a
//! type reference keeps (``System.Collections.Generic.List<System.Int32>``), where positional
//! `` `N `` and ``` ``N ``` name the type's and the method's own parameters.

use crate::base::convert::type_syntax::Whitespace;
use crate::base::convert::{Names, Scope, TypeSyntax};
use crate::model::{Origin, TypeRef};
use std::collections::BTreeMap;

/// Reads CLR type text against the type uids the pages declare and the package they belong to.
pub(crate) struct Types {
    /// The package and the declared type uids.
    names: Names,
    /// The DocFX kind of each declared type uid.
    kinds: BTreeMap<String, &'static str>,
}

impl Types {
    /// The CLR type syntax: `?` nullable, `[]`, `[,]` and `*` element types, generics looked up
    /// with their arity, and the `System` and `Microsoft` namespaces as the platform's.
    const SYNTAX: TypeSyntax = TypeSyntax::new(".")
        .with_whitespace(Whitespace::Trim)
        .with_nullable_suffix('?')
        .with_array("[]")
        .with_pointer('*')
        .with_rank_arrays()
        .with_arity_lookup()
        .with_own_first()
        .with_stdlib(&["System", "Microsoft"]);

    /// Common value types, so a missing `?` on them is not read as not-annotated.
    const VALUE_TYPES: &'static str = "System.Boolean System.Byte System.SByte System.Char \
        System.Decimal System.Double System.Single System.Int16 System.Int32 System.Int64 \
        System.UInt16 System.UInt32 System.UInt64 System.Int128 System.UInt128 System.IntPtr \
        System.UIntPtr System.Half System.Guid System.DateTime System.DateTimeOffset \
        System.TimeSpan System.DateOnly System.TimeOnly System.ValueTuple System.Nullable \
        System.Void";

    /// Each C# keyword type and its name in `System`.
    const KEYWORDS: &'static str = "bool:Boolean byte:Byte sbyte:SByte char:Char decimal:Decimal \
        double:Double float:Single int:Int32 uint:UInt32 long:Int64 ulong:UInt64 short:Int16 \
        ushort:UInt16 nint:IntPtr nuint:UIntPtr object:Object dynamic:Object string:String \
        void:Void";

    /// The types of a package, each uid with its DocFX kind; a later kind for a uid wins.
    pub(crate) fn new(package: &str, kinds: impl Iterator<Item = (String, &'static str)>) -> Self {
        let kinds: BTreeMap<String, &'static str> = kinds.collect();
        Self {
            names: Names::new(package).with_declared(kinds.keys().cloned()),
            kinds,
        }
    }

    /// The package the types belong to.
    pub(crate) fn package(&self) -> &str {
        self.names.package()
    }

    /// The reference of a CLR type text, with the type parameters in `scope`.
    pub(crate) fn parse(&self, clr: &str, scope: &Scope) -> TypeRef {
        Self::SYNTAX.parse(clr, scope, &self.names)
    }

    /// The reference of a constraint; `class`, `struct`, `new()` and the like are builtin.
    pub(crate) fn bound(&self, text: &str, scope: &Scope) -> TypeRef {
        let t = self.parse(text, scope);
        let special = "class struct new() notnull unmanaged default".split(' ');
        let origin = match special.clone().any(|s| s == text) {
            true => Origin::Builtin,
            false => t.origin,
        };
        TypeRef { origin, ..t }
    }

    /// The reference of a type `shown` as C# text with the DocFX `uid`. A `?` in the shown text
    /// makes it annotated; a reference type without one is not-annotated in nullable context 1;
    /// value types and type parameters are otherwise unknown.
    pub(crate) fn reference(
        &self,
        uid: &str,
        shown: &str,
        scope: &Scope,
        context: Option<u8>,
    ) -> TypeRef {
        let annotated = shown.trim_end().ends_with('?');
        let plain = uid
            .strip_prefix("System.Nullable{")
            .and_then(|u| u.strip_suffix('}'));
        let clr = Self::clr(plain.unwrap_or(uid), scope);
        let t = self.parse(&format!("{clr}{}", if annotated { "?" } else { "" }), scope);
        let base = t.text.split(['<', '?', '[', '*']).next().unwrap_or("");
        let value = Self::VALUE_TYPES.split_whitespace().any(|v| v == base)
            || t.target
                .as_deref()
                .and_then(|x| self.kinds.get(x))
                .is_some_and(|k| matches!(*k, "struct" | "enum"));
        let nullable = match (annotated, value || t.origin == Origin::TypeParam) {
            (true, _) => Some(true),
            (_, true) => None,
            _ => (context == Some(1)).then_some(false),
        };
        TypeRef { nullable, ..t }
    }

    /// The CLR text of a uid: `{` and `}` become angle brackets, `{T}` the name `T`, positional
    /// `` `N `` and ``` ``N ``` the scope's type and method parameters, and the by-ref `@` goes.
    pub(crate) fn clr(uid: &str, scope: &Scope) -> String {
        let chars: Vec<char> = uid.chars().filter(|c| *c != '@').collect();
        Self::clr_from(&chars, ' ', scope)
    }

    /// The CLR text of `rest`, where `prev` is the character before it.
    fn clr_from(rest: &[char], prev: char, scope: &Scope) -> String {
        let Some((&c, tail)) = rest.split_first() else {
            return String::new();
        };
        let named = prev.is_alphanumeric() || "_.`>".contains(prev);
        let (text, used) = match c {
            '{' if named => ("<".to_string(), 1),
            '{' => {
                let close = tail.iter().position(|&x| x == '}');
                let name: String = tail[..close.unwrap_or(tail.len())].iter().collect();
                let used = close.map_or(rest.len(), |at| at + 2);
                (Self::positional(&name, scope), used)
            }
            '}' => (">".to_string(), 1),
            '`' if " (,<{".contains(prev) => {
                let double = tail.first() == Some(&'`');
                let marks = 1 + usize::from(double);
                let digits = rest[marks..].iter().take_while(|x| x.is_ascii_digit());
                let digits = digits.count();
                let name: String = rest[..marks + digits].iter().collect();
                (Self::positional(&name, scope), marks + digits)
            }
            _ => (c.to_string(), 1),
        };
        text + &Self::clr_from(&rest[used..], rest[used - 1], scope)
    }

    /// The name a positional `` `N `` or ``` ``N ``` gives in the scope, else the text itself.
    fn positional(name: &str, scope: &Scope) -> String {
        let found = match name.strip_prefix("``") {
            Some(digits) => digits.parse().ok().and_then(|n| scope.method_param_at(n)),
            None => name
                .strip_prefix('`')
                .and_then(|digits| digits.parse().ok())
                .and_then(|n| scope.type_param_at(n)),
        };
        found.unwrap_or(name).to_string()
    }

    /// The uid of a type shown as C# text (`Dictionary<string, List<int?>>[]`), with `{}` around
    /// type arguments. Keywords become CLR names, the page's links resolve the names they show
    /// unless `scope` holds them, other names stay as written and `?` markers go.
    pub(crate) fn uid(text: &str, links: &BTreeMap<String, String>, scope: &Scope) -> String {
        let chars: Vec<char> = text.chars().filter(|c| *c != '?').collect();
        Self::uid_at(&chars, 0, links, scope).0
    }

    /// The uid of the type at `pos`, and the position after it.
    fn uid_at(
        chars: &[char],
        pos: usize,
        links: &BTreeMap<String, String>,
        scope: &Scope,
    ) -> (String, usize) {
        let pos = Self::skip_space(chars, pos);
        let (uid, end) = if chars.get(pos) == Some(&'(') {
            let (items, end) = Self::uid_list(chars, pos + 1, ')', links, scope);
            match items.as_slice() {
                [only] => (only.clone(), end),
                _ => (format!("System.ValueTuple{{{}}}", items.join(",")), end),
            }
        } else {
            let word = |c: &&char| c.is_alphanumeric() || matches!(c, '_' | '.' | '@');
            let end = pos + chars[pos..].iter().take_while(word).count();
            let name: String = chars[pos..end].iter().collect();
            if name.is_empty() {
                return (name, pos);
            }
            let base = match Self::keyword(&name) {
                Some(clr) => clr,
                None if scope.contains(&name) => name,
                None => links.get(&name).cloned().unwrap_or(name),
            };
            if chars.get(end) == Some(&'<') {
                let (args, end) = Self::uid_list(chars, end + 1, '>', links, scope);
                let arity = (!base.contains('`')).then(|| format!("`{}", args.len()));
                let base = base + arity.as_deref().unwrap_or("");
                (format!("{base}{{{}}}", args.join(",")), end)
            } else {
                (base, end)
            }
        };
        Self::ranks(chars, end, uid)
    }

    /// The uid with the `[...]` groups that follow it appended, and the position after them.
    fn ranks(chars: &[char], pos: usize, uid: String) -> (String, usize) {
        if chars.get(pos) != Some(&'[') {
            return (uid, pos);
        }
        let close = chars[pos..].iter().position(|&x| x == ']');
        let end = close.map_or(chars.len(), |at| pos + at + 1);
        let group: String = chars[pos..end].iter().collect();
        Self::ranks(chars, end, uid + &group)
    }

    /// The uids of a comma-separated list, up to and past the `close` character.
    fn uid_list(
        chars: &[char],
        pos: usize,
        close: char,
        links: &BTreeMap<String, String>,
        scope: &Scope,
    ) -> (Vec<String>, usize) {
        let pos = Self::skip_space(chars, pos);
        match chars.get(pos) {
            None => (vec![], pos),
            Some(&c) if c == close => (vec![], pos + 1),
            Some(',') => Self::uid_list(chars, pos + 1, close, links, scope),
            Some(_) => {
                let (item, next) = Self::uid_at(chars, pos, links, scope);
                let next = if next == pos { pos + 1 } else { next };
                let (rest, end) = Self::uid_list(chars, next, close, links, scope);
                (std::iter::once(item).chain(rest).collect(), end)
            }
        }
    }

    /// The first position at or after `pos` that holds no whitespace.
    fn skip_space(chars: &[char], pos: usize) -> usize {
        pos + chars[pos.min(chars.len())..]
            .iter()
            .take_while(|c| c.is_whitespace())
            .count()
    }

    /// The CLR name of a C# keyword type.
    pub(crate) fn keyword(word: &str) -> Option<String> {
        let pairs = Self::KEYWORDS
            .split(' ')
            .filter_map(|pair| pair.split_once(':'));
        let found = pairs.clone().find(|(keyword, _)| *keyword == word);
        found.map(|(_, name)| format!("System.{name}"))
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "types.test.rs"]
mod tests;
