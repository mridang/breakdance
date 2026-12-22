//! Written Dart type texts, and the grading of a change between an old and a new text.

use super::hierarchy::Hierarchy;

/// A written Dart type text, such as `List<int>?`.
pub struct TypeText;

impl TypeText {
    /// The simple name of a written type: without a trailing `?` and without generic arguments.
    pub fn simple_name(text: &str) -> String {
        let unmarked = text.strip_suffix('?').unwrap_or(text);
        unmarked.split('<').next().unwrap_or(unmarked).to_string()
    }

    /// A type text that admits null: a trailing `?`, `dynamic` or `Null`.
    pub fn admits_null(text: &str) -> bool {
        text.ends_with('?') || text == "dynamic" || text == "Null"
    }

    /// The text with the parameter names of its function types left out: `void Function(int a)`
    /// is `void Function(int)`. A name is no part of a function type, so two texts that differ
    /// only in these names are the same type.
    pub fn without_parameter_names(text: &str) -> String {
        let Some(at) = text.find("Function(") else {
            return text.to_string();
        };
        let open = at + "Function".len();
        let mut depth = 0i64;
        let mut close = None;
        for (i, c) in text[open..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(open + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(close) = close else {
            return text.to_string();
        };
        let params = Self::split_top_level(&text[open + 1..close]);
        let params: Vec<String> = params.iter().map(|p| Self::unnamed(p)).collect();
        let rest = Self::without_parameter_names(&text[close + 1..]);
        format!("{}({}){}", &text[..open], params.join(", "), rest)
    }

    /// The text split at its top-level commas.
    fn split_top_level(text: &str) -> Vec<&str> {
        let mut parts = Vec::new();
        let mut depth = 0i64;
        let mut start = 0;
        for (i, c) in text.char_indices() {
            match c {
                '<' | '(' => depth += 1,
                '>' | ')' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(text[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
        parts.push(text[start..].trim());
        parts.into_iter().filter(|p| !p.is_empty()).collect()
    }

    /// One parameter of a function type without its name, keeping its brackets.
    fn unnamed(param: &str) -> String {
        let open = param.starts_with(['{', '[']);
        let close = param.ends_with(['}', ']']);
        let inner = param
            .trim_start_matches(['{', '['])
            .trim_end_matches(['}', ']']);
        let inner = Self::without_parameter_names(inner.trim());
        let words = inner.trim().rsplit_once(char::is_whitespace);
        let named = words.filter(|(rest, last)| {
            let ident = last
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '$')
                && !last.is_empty();
            let rest = rest.trim();
            ident && !rest.is_empty() && rest != "required" && rest != "covariant"
        });
        let kept = named.map_or(inner.trim().to_string(), |(rest, _)| {
            rest.trim().to_string()
        });
        format!(
            "{}{}{}",
            if open { &param[..1] } else { "" },
            kept,
            if close { &param[param.len() - 1..] } else { "" }
        )
    }

    /// The text with each identifier named in `renames` replaced by the name it maps to, all at
    /// once: `T?` with `T` to `E` is `E?`.
    pub fn renamed(text: &str, renames: &[(String, String)]) -> String {
        let mut out = String::new();
        let mut word = String::new();
        let flush = |word: &mut String, out: &mut String| {
            let to = renames.iter().find(|(from, _)| from == word);
            out.push_str(to.map_or(word.as_str(), |(_, to)| to.as_str()));
            word.clear();
        };
        for c in text.chars() {
            if c.is_alphanumeric() || c == '_' || c == '$' {
                word.push(c);
            } else {
                flush(&mut word, &mut out);
                out.push(c);
            }
        }
        flush(&mut word, &mut out);
        out
    }

    /// A record type, written with a leading parenthesis.
    pub(crate) fn is_record(text: &str) -> bool {
        text.trim_start().starts_with('(')
    }

    /// A type text that mentions `dynamic`.
    pub(crate) fn mentions_dynamic(text: &str) -> bool {
        text.contains("dynamic")
    }
}

/// One type before and after a change, graded against the class hierarchy.
pub(crate) struct TypeChange<'a> {
    old: &'a str,
    new: &'a str,
    hierarchy: &'a Hierarchy,
}

impl<'a> TypeChange<'a> {
    /// Pairs the written type of the old snapshot with the one of the new snapshot, graded against
    /// the hierarchy.
    pub(crate) fn new(old: &'a str, new: &'a str, hierarchy: &'a Hierarchy) -> Self {
        TypeChange {
            old,
            new,
            hierarchy,
        }
    }

    /// True when either side is a record type.
    pub(crate) fn involves_record(&self) -> bool {
        TypeText::is_record(self.old) || TypeText::is_record(self.new)
    }

    /// True when either side mentions `dynamic`.
    pub(crate) fn involves_dynamic(&self) -> bool {
        TypeText::mentions_dynamic(self.old) || TypeText::mentions_dynamic(self.new)
    }

    /// True when the snapshot cannot settle the change: a function type, or a name that is neither
    /// a builtin nor a class declared in either snapshot (a type parameter, an external type).
    pub(crate) fn is_undecided(&self) -> bool {
        if [self.old, self.new]
            .iter()
            .any(|t| t.contains("Function") || t.contains("->"))
        {
            return true;
        }
        let (a, b) = (
            TypeText::simple_name(self.old),
            TypeText::simple_name(self.new),
        );
        a != b && !(self.hierarchy.knows(&a) && self.hierarchy.knows(&b))
    }

    /// A value of the old type may be passed where the new type is expected (a parameter, or a
    /// field written to).
    pub(crate) fn accepted_as_argument(&self) -> bool {
        let (on, nn) = (
            TypeText::simple_name(self.old),
            TypeText::simple_name(self.new),
        );
        if nn == "dynamic" {
            return true;
        }
        if self.old == "dynamic" && self.new == "Object?" {
            return true;
        }
        if TypeText::admits_null(self.old) && !TypeText::admits_null(self.new) {
            return false;
        }
        (on == nn && self.args_accepted(|pair| pair.accepted_as_argument()))
            || self.hierarchy.is_subtype(&on, &nn)
    }

    /// A value read where the old type was declared is still accepted as the new type (a return,
    /// or a field read).
    pub(crate) fn accepted_as_read(&self) -> bool {
        let (on, nn) = (
            TypeText::simple_name(self.old),
            TypeText::simple_name(self.new),
        );
        if on == "dynamic" {
            return nn == "dynamic";
        }
        if TypeText::admits_null(self.new) && !TypeText::admits_null(self.old) {
            return false;
        }
        (on == nn && self.args_accepted(|pair| pair.accepted_as_read()))
            || self.hierarchy.is_subtype(&nn, &on)
    }

    /// Whether the type arguments of the two texts, read in the same direction, are all accepted.
    /// `Future<Network>` read as `Future<Object>` is not, because a `Network` read now gets an
    /// `Object`. A pair the snapshot cannot decide is not reported, as at the top level, and texts
    /// whose argument counts differ are not graded.
    fn args_accepted(&self, accepts: impl Fn(&TypeChange<'a>) -> bool) -> bool {
        match (type_args(self.old), type_args(self.new)) {
            (Some(old), Some(new)) if old.len() == new.len() => {
                old.into_iter().zip(new).all(|(o, n)| {
                    let pair = TypeChange::new(o, n, self.hierarchy);
                    pair.is_undecided() || accepts(&pair)
                })
            }
            _ => true,
        }
    }

    /// A read of the type breaks: records are breaking; otherwise the readers must still accept
    /// the value.
    pub(crate) fn breaks_readers(&self) -> bool {
        self.involves_record() || (!self.is_undecided() && !self.accepted_as_read())
    }

    /// A parameter whose type changed breaks: records are breaking; otherwise the old values must
    /// still be accepted as the new type. A `dynamic` side is never graded.
    pub(crate) fn breaks_argument(&self) -> bool {
        if self.involves_dynamic() {
            return false;
        }
        self.involves_record() || (!self.is_undecided() && !self.accepted_as_argument())
    }

    /// A writable field whose type changed breaks: it is read and written, so both directions
    /// must hold. A `dynamic` side is never graded.
    pub(crate) fn breaks_field(&self) -> bool {
        if self.involves_record() {
            return true;
        }
        !(self.involves_dynamic()
            || self.is_undecided()
            || (self.accepted_as_argument() && self.accepted_as_read()))
    }
}

/// The written type arguments of a generic type text, split at the top level: `Map<K, V>?` gives
/// `K` and `V`. A text without an argument list gives none.
fn type_args(text: &str) -> Option<Vec<&str>> {
    let inner = text.strip_suffix('?').unwrap_or(text).trim_end();
    let open = inner.find('<')?;
    let body = inner[open + 1..].strip_suffix('>')?;
    let mut args = Vec::new();
    let mut depth = 0i64;
    let mut start = 0;
    for (i, c) in body.char_indices() {
        match c {
            '<' | '(' => depth += 1,
            '>' | ')' => depth -= 1,
            ',' if depth == 0 => {
                args.push(body[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    args.push(body[start..].trim());
    Some(args)
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "type_change.test.rs"]
mod tests;
