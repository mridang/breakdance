//! The declared type text of a symbol, parameter or return, and the conservative assignability
//! check the type rules use to tell a widening or a narrowing from a break.

use crate::languages::typescript::object::{MemberType, ObjectLiteral, ObjectMember};

/// The definitions of the type aliases a type text may name, by alias name. A name with no
/// definition is an unknown type and is compared as written.
pub(crate) trait Aliases {
    /// The text an alias of this name stands for, when the snapshot declares one.
    fn definition(&self, name: &str) -> Option<String>;

    /// The written default of each type parameter of the generic alias `name`, by position, when
    /// the snapshot records one. A parameter without a default is `None`. A name with no recorded
    /// defaults is `None`.
    fn defaults(&self, _name: &str) -> Option<Vec<Option<String>>> {
        None
    }

    /// An old type text read in the names of the new version: each type parameter the new
    /// declaration renames is written as its new name. The text as written when none is renamed.
    fn old_side(&self, text: &str) -> String {
        text.to_string()
    }

    /// A new type text read as the existing uses of the old version see it: each type parameter
    /// the new declaration adds with a default is written as that default.
    fn new_side(&self, text: &str) -> String {
        text.to_string()
    }
}

/// The source text of a declared type, such as `string`, `"a" | "b"` or `Map<string, number>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypeText(String);

impl TypeText {
    /// How deep an alias may refer to aliases before the check gives up and keeps the finding.
    const DEPTH: usize = 16;

    /// A type text holding `text`.
    pub(crate) fn new(text: impl Into<String>) -> TypeText {
        TypeText(text.into())
    }

    /// The type's source text.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// A conservative check that every value of this type fits `dst`, with the names in either
    /// text expanded to the alias definitions `aliases` gives. Anything not provably assignable is
    /// not, so the caller keeps the finding.
    pub(crate) fn assignable_with(&self, dst: &TypeText, aliases: &dyn Aliases) -> bool {
        let src = Self::drop_default_args(self.as_str(), aliases);
        let dst = Self::drop_default_args(dst.as_str(), aliases);
        Self::fits(&src, &dst, aliases, Self::DEPTH)
    }

    /// The text with each generic reference's trailing arguments removed when they equal the
    /// defaults the alias declares for those parameters, so `Matcher<string>` reads as `Matcher`
    /// when `Matcher<T = string>` declares that default. An argument that differs from its default,
    /// or a parameter with no default, stays. References nested in the text are read the same way.
    fn drop_default_args(text: &str, aliases: &dyn Aliases) -> String {
        let Some(open) = text.find('<') else {
            return text.to_string();
        };
        let before = &text[..open];
        let head_start = before
            .char_indices()
            .rev()
            .find(|&(_, c)| !Self::is_word_char(c))
            .map_or(0, |(i, c)| i + c.len_utf8());
        let head = &before[head_start..];
        let depth = Self::nesting(before).0;
        let close = text[open + 1..]
            .char_indices()
            .find(|&(i, c)| c == '>' && Self::nesting(&text[..open + 1 + i]).0 == depth + 1)
            .map(|(i, _)| open + 1 + i);
        let Some(close) = close.filter(|_| Self::is_name(head)) else {
            return text.to_string();
        };
        let args: Vec<String> = Self::split_top(&text[open + 1..close], ',')
            .into_iter()
            .map(|arg| Self::drop_default_args(arg, aliases))
            .collect();
        let defaults = aliases.defaults(head).unwrap_or_default();
        let is_default =
            |i: usize| defaults.get(i).and_then(|d| d.as_deref()) == Some(args[i].as_str());
        let kept = (0..args.len())
            .rev()
            .find(|&i| !is_default(i))
            .map_or(0, |i| i + 1);
        let reference = if kept == 0 {
            head.to_string()
        } else {
            format!("{head}<{}>", args[..kept].join(", "))
        };
        let rest = Self::drop_default_args(&text[close + 1..], aliases);
        format!("{}{reference}{rest}", &text[..head_start])
    }

    /// Whether the character can appear in a name.
    fn is_word_char(c: char) -> bool {
        c.is_alphanumeric() || c == '_' || c == '$'
    }

    /// The text-level check behind `assignable_to`: equal text, `any` or `unknown`, an alias
    /// expanded to its definition, a literal, a union whose members all fit or a union with a
    /// member accepting the source, and a generic whose arguments fit argument by argument.
    fn fits(src: &str, dst: &str, aliases: &dyn Aliases, depth: usize) -> bool {
        let (src, dst) = (src.trim(), dst.trim());
        if src == dst || dst == "any" || dst == "unknown" {
            return true;
        }
        if dst == "boolean" && Self::is_type_predicate(src) {
            return true;
        }
        if depth == 0 {
            return false;
        }
        if let Some(def) = Self::alias(src, aliases) {
            return Self::fits(&def, dst, aliases, depth - 1);
        }
        if let Some(def) = Self::alias(dst, aliases) {
            return Self::fits(src, &def, aliases, depth - 1);
        }
        let src_members = Self::union_members(src);
        if src_members.len() > 1 {
            return src_members
                .iter()
                .all(|m| Self::fits(m, dst, aliases, depth - 1));
        }
        let dst_members = Self::union_members(dst);
        if dst_members.len() > 1 {
            return dst_members
                .iter()
                .any(|m| Self::fits(src, m, aliases, depth - 1));
        }
        if let (Some((src_ro, src_item)), Some((dst_ro, dst_item))) =
            (Self::array(src), Self::array(dst))
        {
            return (dst_ro || !src_ro) && Self::fits(src_item, dst_item, aliases, depth - 1);
        }
        if let (Some((src_key, src_value)), Some((dst_key, dst_value))) =
            (Self::keyed(src), Self::keyed(dst))
        {
            return Self::fits(&src_key, &dst_key, aliases, depth - 1)
                && Self::fits(&src_value, &dst_value, aliases, depth - 1);
        }
        if let (Some((head, args)), Some((dst_head, dst_args))) =
            (Self::generic(src), Self::generic(dst))
        {
            let same = head == dst_head && args.len() == dst_args.len();
            return same
                && args
                    .iter()
                    .zip(&dst_args)
                    .all(|(a, b)| Self::fits(a, b, aliases, depth - 1));
        }
        if let (Some(from), Some(to)) = (Self::tuple(src), Self::tuple(dst)) {
            return Self::tuple_fits(&from, &to, aliases, depth - 1);
        }
        Self::literal_base(src).is_some_and(|base| base == dst)
    }

    /// The key type and the value type of a type that maps one key type to one value type, written
    /// `Record<K, T>` or as the index signature `{ [key: K]: T }`, which are the same type.
    fn keyed(text: &str) -> Option<(String, String)> {
        match Self::generic(text) {
            Some(("Record", args)) => match args.as_slice() {
                [key, value] => Some((key.trim().to_string(), value.trim().to_string())),
                _ => None,
            },
            _ => ObjectLiteral::index_signature(text),
        }
    }

    /// Whether the text is a type predicate, `value is Type` or `this is Type`, which a function
    /// returns as a boolean.
    fn is_type_predicate(text: &str) -> bool {
        text.split_once(" is ").is_some_and(|(subject, narrowed)| {
            Self::is_name(subject) && !narrowed.trim().is_empty()
        })
    }

    /// The elements of a tuple type such as `[string, number?]`, each with its type and whether
    /// it is optional. A rest element, or text that is not a tuple, gives none.
    fn tuple(text: &str) -> Option<Vec<(String, bool)>> {
        let inner = text.strip_prefix('[')?.strip_suffix(']')?;
        (Self::nesting(inner) == (0, false)).then_some(())?;
        Self::split_top(inner, ',')
            .into_iter()
            .filter(|element| !element.is_empty())
            .map(|element| {
                let label = element
                    .split_once(':')
                    .map(|(name, ty)| (name.trim(), ty.trim()))
                    .filter(|(name, _)| Self::is_name(name.trim_end_matches('?')));
                match label {
                    Some((name, ty)) => Some((ty.to_string(), name.ends_with('?'))),
                    None => match element.strip_suffix('?') {
                        Some(ty) => Some((ty.trim().to_string(), true)),
                        None => (!element.starts_with("...")).then(|| (element.to_string(), false)),
                    },
                }
            })
            .collect()
    }

    /// Whether every value of the tuple `from` fits the tuple `to`: no element beyond the ones
    /// `to` has, an optional element only where `to` allows it, each element type fitting, and
    /// each element `from` lacks optional in `to`.
    fn tuple_fits(
        from: &[(String, bool)],
        to: &[(String, bool)],
        aliases: &dyn Aliases,
        depth: usize,
    ) -> bool {
        from.len() <= to.len()
            && to
                .iter()
                .enumerate()
                .all(|(i, (ty, optional))| match from.get(i) {
                    Some((src, src_optional)) => {
                        (*optional || !src_optional) && Self::fits(src, ty, aliases, depth)
                    }
                    None => *optional,
                })
    }

    /// Whether this object literal type becomes `newer` by gaining optional members only, with
    /// every member it had kept as written. Code that reads or writes the old type still does.
    pub(crate) fn gains_optional_members(&self, newer: &TypeText) -> bool {
        let (Some(old), Some(new)) = (
            ObjectLiteral::parse(self.as_str()),
            ObjectLiteral::parse(newer.as_str()),
        ) else {
            return false;
        };
        let property = |m: &ObjectMember| match &m.member {
            MemberType::Property(Some(ty)) => Some((m.optional, m.readonly, ty.clone())),
            _ => None,
        };
        let kept = old.members().iter().all(|before| {
            let found = new.members().iter().find(|m| m.name == before.name);
            property(before).is_some() && found.and_then(property) == property(before)
        });
        let added = new
            .members()
            .iter()
            .filter(|m| !old.members().iter().any(|b| b.name == m.name));
        kept && old.members().len() < new.members().len() && added.into_iter().all(|m| m.optional)
    }

    /// The definition of `text` when it is a bare name that an alias declares.
    fn alias(text: &str, aliases: &dyn Aliases) -> Option<String> {
        Self::is_name(text)
            .then(|| aliases.definition(text))
            .flatten()
    }

    /// Whether the text is a bare identifier, such as `ReleaseType`.
    fn is_name(text: &str) -> bool {
        let mut chars = text.chars();
        chars
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_' || c == '$')
            && chars.all(|c| c.is_alphanumeric() || c == '_' || c == '$')
    }

    /// The head and the arguments of a generic type such as `Promise<void>`, when the text is
    /// exactly one generic, with its `<` closed by its final `>`.
    fn generic(text: &str) -> Option<(&str, Vec<&str>)> {
        let open = text.find('<')?;
        let inner = text.strip_suffix('>')?.get(open + 1..)?;
        let head = &text[..open];
        let closes_last = Self::nesting(&text[..text.len() - 1]).0 == 1;
        let args = Self::split_top(inner, ',');
        (Self::is_name(head) && closes_last).then_some((head, args))
    }

    /// Whether the text is an array type, written `T[]`, `readonly T[]`, `Array<T>` or
    /// `ReadonlyArray<T>`, with whether it is read-only and its item type.
    fn array(text: &str) -> Option<(bool, &str)> {
        let (readonly, rest) = match text.strip_prefix("readonly ") {
            Some(rest) => (true, rest.trim_start()),
            None => (false, text),
        };
        if let Some(item) = rest.strip_suffix("[]").and_then(Self::plain_item) {
            return Some((readonly, item));
        }
        let (head, args) = Self::generic(text)?;
        match (head, args.as_slice()) {
            ("Array", [item]) => Some((false, item)),
            ("ReadonlyArray", [item]) => Some((true, item)),
            _ => None,
        }
    }

    /// The text when it can be the item type of `T[]` without parentheses.
    fn plain_item(item: &str) -> Option<&str> {
        let simple = !item.contains("=>")
            && Self::split_top(item, '|').len() == 1
            && Self::split_top(item, '&').len() == 1;
        let closed = Self::nesting(item) == (0, false);
        (simple && closed && !item.is_empty()).then_some(item)
    }

    /// Whether this function type becomes `newer` by gaining optional or rest parameters after
    /// the ones it has, with every parameter it had and its return type unchanged. Every callback
    /// and call that fitted the old type fits the new one.
    pub(crate) fn gains_optional_params(&self, newer: &TypeText) -> bool {
        let (Some((old, old_ret)), Some((new, new_ret))) = (
            Self::function(self.as_str()),
            Self::function(newer.as_str()),
        ) else {
            return false;
        };
        let item = |p: &str| {
            let (rest, p) = p.strip_prefix("...").map_or((false, p), |p| (true, p));
            let (name, ty) = p.split_once(':').unwrap_or((p, ""));
            (rest, name.trim().ends_with('?'), ty.trim().to_string())
        };
        let (old, new): (Vec<_>, Vec<_>) = (
            old.iter().map(|p| item(p)).collect(),
            new.iter().map(|p| item(p)).collect(),
        );
        old_ret == new_ret
            && new.len() > old.len()
            && old.iter().zip(&new).all(|(a, b)| a == b)
            && new[old.len()..]
                .iter()
                .all(|(rest, optional, _)| *rest || *optional)
            && !old.iter().any(|(rest, _, _)| *rest)
    }

    /// The parameters and the return type of a function type written `(a: A, b?: B) => R`.
    fn function(text: &str) -> Option<(Vec<&str>, &str)> {
        let text = text.trim();
        let inner = text.strip_prefix('(')?;
        let mut depth = 1;
        let close = inner.char_indices().find(|&(_, c)| {
            depth += i32::from(c == '(') - i32::from(c == ')');
            depth == 0
        });
        let close = close.map(|(i, _)| i)?;
        let ret = inner[close + 1..].trim_start().strip_prefix("=>")?.trim();
        let params = Self::split_top(&inner[..close], ',');
        let params = params.into_iter().filter(|p| !p.is_empty()).collect();
        Some((params, ret))
    }

    /// The text with each whole word that `map` names written as what it maps to, all at once. A
    /// word inside a string literal is left alone.
    pub(crate) fn substitute(
        text: &str,
        map: &std::collections::BTreeMap<String, String>,
    ) -> String {
        if map.is_empty() {
            return text.to_string();
        }
        let mut out = String::new();
        let mut word = String::new();
        let mut quoted = false;
        let flush = |word: &mut String, out: &mut String| {
            out.push_str(map.get(word.as_str()).unwrap_or(word));
            word.clear();
        };
        for c in text.chars() {
            if !quoted && Self::is_word_char(c) {
                word.push(c);
                continue;
            }
            flush(&mut word, &mut out);
            quoted ^= c == '"';
            out.push(c);
        }
        flush(&mut word, &mut out);
        out
    }

    /// The primitive a literal type widens to: a string, number or boolean literal.
    fn literal_base(text: &str) -> Option<&'static str> {
        if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
            Some("string")
        } else if text == "true" || text == "false" {
            Some("boolean")
        } else if text.parse::<f64>().is_ok() {
            Some("number")
        } else {
            None
        }
    }

    /// Splits the text on its top-level `|`, leaving nested generics, tuples and object types
    /// whole.
    fn union_members(text: &str) -> Vec<&str> {
        Self::split_top(text, '|')
    }

    /// Splits the text on its top-level occurrences of `sep`, each piece trimmed.
    fn split_top(text: &str, sep: char) -> Vec<&str> {
        let cuts: Vec<usize> = text
            .char_indices()
            .filter(|&(i, c)| c == sep && Self::nesting(&text[..i]) == (0, false))
            .map(|(i, _)| i)
            .collect();
        let starts = std::iter::once(0).chain(cuts.iter().map(|i| i + sep.len_utf8()));
        let ends = cuts.iter().copied().chain(std::iter::once(text.len()));
        starts
            .zip(ends)
            .map(|(start, end)| text[start..end].trim())
            .collect()
    }

    /// The bracket depth and whether a string literal is open at the end of `prefix`.
    fn nesting(prefix: &str) -> (i32, bool) {
        prefix
            .chars()
            .fold((0, false), |(depth, quoted), c| match (c, quoted) {
                ('"', _) => (depth, !quoted),
                (_, true) => (depth, quoted),
                ('<' | '(' | '[' | '{', false) => (depth + 1, quoted),
                ('>' | ')' | ']' | '}', false) => (depth - 1, quoted),
                _ => (depth, quoted),
            })
    }
}

#[cfg(test)]
#[path = "type_text.test.rs"]
mod tests;
