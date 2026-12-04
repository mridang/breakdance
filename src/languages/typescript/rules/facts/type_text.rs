//! The declared type text of a symbol, parameter or return, and the conservative assignability
//! check the type rules use to tell a widening from a break.

use crate::ir::schema;
use anyhow::Result;
use rusqlite::Connection;

/// The source text of a declared type, such as `string`, `"a" | "b"` or `Map<string, number>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypeText(String);

impl TypeText {
    /// A type text holding `text`.
    pub(crate) fn new(text: impl Into<String>) -> TypeText {
        TypeText(text.into())
    }

    /// Reads the text of a stored type, or `None` when the row has no type.
    pub(crate) fn load(conn: &Connection, type_id: Option<i64>) -> Result<Option<TypeText>> {
        type_id
            .map(|id| schema::type_row(conn, id).map(|t| TypeText::new(t.text)))
            .transpose()
    }

    /// The type's source text.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// A conservative check that every value of this type fits `dst`. Anything not provably
    /// assignable is not, so the caller keeps the finding.
    pub(crate) fn assignable_to(&self, dst: &TypeText) -> bool {
        Self::fits(self.as_str(), dst.as_str())
    }

    /// The text-level check behind `assignable_to`: equal text, `any` or `unknown`, a literal or a
    /// union whose members all fit, or a union with a member accepting the source.
    fn fits(src: &str, dst: &str) -> bool {
        let (src, dst) = (src.trim(), dst.trim());
        if src == dst || dst == "any" || dst == "unknown" {
            return true;
        }
        let src_members = Self::union_members(src);
        if src_members.len() > 1 {
            return src_members.iter().all(|m| Self::fits(m, dst));
        }
        let dst_members = Self::union_members(dst);
        if dst_members.len() > 1 {
            return dst_members.iter().any(|m| Self::fits(src, m));
        }
        Self::literal_base(src).is_some_and(|base| base == dst)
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
        let cuts = Self::top_level_pipes(text);
        let starts = std::iter::once(0).chain(cuts.iter().map(|i| i + 1));
        let ends = cuts.iter().copied().chain(std::iter::once(text.len()));
        starts
            .zip(ends)
            .map(|(start, end)| text[start..end].trim())
            .collect()
    }

    /// The byte offsets of every `|` that sits outside brackets and string literals.
    fn top_level_pipes(text: &str) -> Vec<usize> {
        text.char_indices()
            .filter(|&(i, c)| c == '|' && Self::nesting(&text[..i]) == (0, false))
            .map(|(i, _)| i)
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
