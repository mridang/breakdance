//! The declared type text of a symbol, parameter or return, and the conservative assignability
//! check the type rules use to tell a widening or a narrowing from a break.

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
        Self::literal_base(src).is_some_and(|base| base == dst)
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
