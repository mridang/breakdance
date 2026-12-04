//! One bracket and quote scanner for rendered signatures: it finds the top-level parts of a text
//! and the bracket that closes one, and never counts anything inside a string literal.

/// The brackets a scan counts and the characters that open string literals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brackets {
    /// Opening and closing pairs. Each opener adds one level of nesting and each closer removes one.
    pub pairs: &'static [(char, char)],
    /// Characters that open a string literal; the same character closes it. Inside a literal a
    /// backslash escapes the character after it.
    pub quotes: &'static [char],
    /// When on, a `>` that is the head of an arrow (`->` or `=>`) closes nothing.
    pub arrows: bool,
}

/// Round, square and curly brackets.
const ROUND_SQUARE_CURLY: &[(char, char)] = &[('(', ')'), ('[', ']'), ('{', '}')];

/// Round, square and curly brackets, with angle brackets added.
const WITH_ANGLES: &[(char, char)] = &[('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];

/// The string literal quotes: double, single and backtick.
const QUOTES: &[char] = &['"', '\'', '`'];

impl Default for Brackets {
    /// Round, square and curly brackets, with `"`, `'` and backtick as quotes.
    fn default() -> Self {
        Self {
            pairs: ROUND_SQUARE_CURLY,
            quotes: QUOTES,
            arrows: false,
        }
    }
}

impl Brackets {
    /// The default brackets with angle brackets added. With `arrows`, a `->` or `=>` closes nothing.
    pub fn with_angles(arrows: bool) -> Self {
        Self {
            pairs: WITH_ANGLES,
            quotes: QUOTES,
            arrows,
        }
    }
}

/// The scan position after some characters: the depth, the open string literal, whether the next
/// character is escaped, and the previous code character.
#[derive(Clone, Copy, Default)]
struct State {
    depth: i32,
    quote: Option<char>,
    escaped: bool,
    prev: Option<char>,
}

impl State {
    /// The state after one character. Inside a literal only the closing quote matters; outside
    /// one, brackets move the depth and quote characters open a literal.
    fn step(self, c: char, rules: Brackets) -> Self {
        match self.quote {
            Some(_) if self.escaped => Self {
                escaped: false,
                ..self
            },
            Some(_) if c == '\\' => Self {
                escaped: true,
                ..self
            },
            Some(q) if c == q => Self {
                quote: None,
                ..self
            },
            Some(_) => self,
            None => self.code(c, rules),
        }
    }

    /// The state after one character outside every literal.
    fn code(self, c: char, rules: Brackets) -> Self {
        let arrow = rules.arrows && c == '>' && matches!(self.prev, Some('-' | '='));
        let depth = if rules.pairs.iter().any(|&(open, _)| open == c) {
            self.depth + 1
        } else if !arrow && rules.pairs.iter().any(|&(_, close)| close == c) {
            self.depth - 1
        } else {
            self.depth
        };
        Self {
            depth,
            quote: rules.quotes.contains(&c).then_some(c),
            escaped: false,
            prev: Some(c),
        }
    }
}

/// One scanned character: its byte offset, whether it is top-level code, and the depth before and
/// after it.
struct Mark {
    at: usize,
    top: bool,
    before: i32,
    after: i32,
}

impl Brackets {
    /// One mark per character of the text, in order.
    fn marks(self, s: &str) -> Vec<Mark> {
        s.char_indices()
            .scan(State::default(), |state, (at, c)| {
                let top = state.quote.is_none() && state.depth == 0;
                let before = state.depth;
                *state = state.step(c, self);
                Some(Mark {
                    at,
                    top,
                    before,
                    after: state.depth,
                })
            })
            .collect()
    }

    /// Byte offsets of the characters outside brackets and string literals, in order. A quote
    /// that opens a literal at the top level is one of them.
    pub fn top_starts(self, s: &str) -> Vec<usize> {
        self.marks(s)
            .into_iter()
            .filter(|m| m.top)
            .map(|m| m.at)
            .collect()
    }

    /// The byte offset of the first top-level occurrence of `pat`.
    pub fn find_top(self, s: &str, pat: &str) -> Option<usize> {
        self.marks(s)
            .into_iter()
            .find(|m| m.top && s[m.at..].starts_with(pat))
            .map(|m| m.at)
    }

    /// The pieces of `s` between its top-level occurrences of the separator `sep`.
    pub fn split_top(self, s: &str, sep: char) -> Vec<&str> {
        let cuts: Vec<usize> = self
            .marks(s)
            .into_iter()
            .filter(|m| m.top && s[m.at..].starts_with(sep))
            .map(|m| m.at)
            .collect();
        let width = sep.len_utf8();
        let starts = std::iter::once(0).chain(cuts.iter().map(|at| at + width));
        let ends = cuts.iter().copied().chain(std::iter::once(s.len()));
        starts.zip(ends).map(|(from, to)| &s[from..to]).collect()
    }

    /// The byte offset of the bracket that closes the one at `open`, or none when it never does.
    pub fn matching_close(self, s: &str, open: usize) -> Option<usize> {
        self.marks(&s[open..])
            .into_iter()
            .find(|m| m.before > 0 && m.after == 0)
            .map(|m| open + m.at)
    }
}

#[cfg(test)]
#[path = "scan.test.rs"]
mod tests;
