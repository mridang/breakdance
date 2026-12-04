//! A cursor over the characters of one displayed C# type.

/// The characters of a displayed type and the position the parser has reached in them.
pub(crate) struct Cursor {
    chars: Vec<char>,
    pos: usize,
}

impl Cursor {
    /// A cursor at the start of the text, with the nullable markers dropped.
    pub(crate) fn new(text: &str) -> Self {
        let chars = text.chars().filter(|c| *c != '?').collect();
        Self { chars, pos: 0 }
    }

    /// The character at the position, when there is one.
    pub(crate) fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    /// Moves past the character at the position.
    pub(crate) fn bump(&mut self) {
        self.pos += 1;
    }

    /// The position as a character index.
    pub(crate) fn position(&self) -> usize {
        self.pos
    }

    /// Moves past characters while `keep` holds.
    pub(crate) fn skip_while(&mut self, keep: impl Fn(char) -> bool) {
        while self.peek().is_some_and(&keep) {
            self.bump();
        }
    }

    /// The text from `start` up to the position.
    pub(crate) fn since(&self, start: usize) -> String {
        self.chars[start..self.pos].iter().collect()
    }
}
