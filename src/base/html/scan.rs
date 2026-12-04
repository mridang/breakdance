//! One bracket and quote scanner for rendered signatures: it finds the top-level parts of a text
//! and the bracket that closes one, and never counts anything inside a string literal.

/// The nesting a scan counts. Round, square and curly brackets always count; the rest is opt-in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Brackets {
    /// Also count `<` as an opener and `>` as a closer.
    pub angles: bool,
    /// With `angles`, a `>` that is the head of an arrow (`->`) does not close anything.
    pub arrows: bool,
}

/// The scan position: depth, open quote, pending escape, and the previous code character.
#[derive(Default)]
struct State {
    depth: i32,
    quote: Option<char>,
    escaped: bool,
    prev: Option<char>,
}

impl State {
    /// Consumes one character and reports whether it is code, that is outside every literal.
    fn code(&mut self, c: char, rules: Brackets) -> bool {
        if let Some(q) = self.quote {
            if self.escaped {
                self.escaped = false;
            } else if c == '\\' {
                self.escaped = true;
            } else if c == q {
                self.quote = None;
            }
            return false;
        }
        let arrow = rules.arrows && c == '>' && self.prev == Some('-');
        self.prev = Some(c);
        match c {
            '\'' | '"' => self.quote = Some(c),
            '(' | '[' | '{' => self.depth += 1,
            ')' | ']' | '}' => self.depth -= 1,
            '<' if rules.angles => self.depth += 1,
            '>' if rules.angles && !arrow => self.depth -= 1,
            _ => {}
        }
        true
    }
}

impl Brackets {
    /// Byte offsets of the characters outside brackets and string literals, in order. A quote
    /// that opens a literal at the top level is one of them.
    pub fn top_starts(self, s: &str) -> Vec<usize> {
        let mut state = State::default();
        let mut out = vec![];
        for (i, c) in s.char_indices() {
            let top = state.depth == 0;
            if state.code(c, self) && top {
                out.push(i);
            }
        }
        out
    }

    /// The byte offset of the first top-level occurrence of `pat`.
    pub fn find_top(self, s: &str, pat: &str) -> Option<usize> {
        let starts = self.top_starts(s);
        starts.into_iter().find(|&i| s[i..].starts_with(pat))
    }

    /// The pieces of `s` between its top-level occurrences of the separator `sep`.
    pub fn split_top(self, s: &str, sep: char) -> Vec<&str> {
        let mut out = vec![];
        let mut start = 0;
        for i in self.top_starts(s) {
            if s[i..].starts_with(sep) {
                out.push(&s[start..i]);
                start = i + sep.len_utf8();
            }
        }
        out.push(&s[start..]);
        out
    }

    /// The byte offset of the bracket that closes the one at `open`, or none when it never does.
    pub fn matching_close(self, s: &str, open: usize) -> Option<usize> {
        let mut state = State::default();
        for (i, c) in s[open..].char_indices() {
            let before = state.depth;
            state.code(c, self);
            if before > 0 && state.depth == 0 {
                return Some(open + i);
            }
        }
        None
    }
}

#[cfg(test)]
#[path = "scan.test.rs"]
mod tests;
