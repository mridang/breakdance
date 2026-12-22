//! Numbered source lines as a docs page prints them, and the lines that declare names in them. A
//! pdoc page embeds its module's source and a mkdocstrings class its own, so an object the page
//! gives no line for can take the line of its declaration from there. Nothing here reads a source
//! file: the text and its numbers are both the page's.

/// Consecutive source lines and the number of the first one.
pub(super) struct Listing {
    /// The number of the first line.
    first: u32,
    /// The text of each line, without its line break.
    lines: Vec<String>,
}

impl Listing {
    /// The listing of `lines`, the first of which is numbered `first`.
    pub(super) fn new(first: u32, lines: Vec<String>) -> Self {
        Listing { first, lines }
    }

    /// The lines from `start` on, `length` of them, when this listing holds them all.
    fn slice(&self, start: u32, length: usize) -> Option<&[String]> {
        let at = usize::try_from(start.checked_sub(self.first)?).ok()?;
        self.lines.get(at..at.checked_add(length)?)
    }

    /// The part of this listing that holds the text of `block`, numbered as here. The block's own
    /// number only says where to look: pdoc 15.0.4 prints it one too high, so the text is compared
    /// at the line before it and at the line itself. None when it is at neither.
    pub(super) fn anchored(&self, block: &Listing) -> Option<Listing> {
        let same = |found: &[String]| {
            found
                .iter()
                .map(|line| line.trim_end())
                .eq(block.lines.iter().map(|line| line.trim_end()))
        };
        [block.first.checked_sub(1), Some(block.first)]
            .into_iter()
            .flatten()
            .find(|start| self.slice(*start, block.lines.len()).is_some_and(same))
            .map(|start| Listing::new(start, block.lines.clone()))
    }

    /// The number of the first line.
    #[cfg(test)]
    pub(super) fn first(&self) -> u32 {
        self.first
    }

    /// The line of the `def` or `class` that this object's own listing declares it on: its first
    /// line, or the line after its decorators. The first line when no such line is there.
    pub(super) fn declaration(&self) -> u32 {
        self.statements(self.indent())
            .into_iter()
            .find(|(_, text)| {
                let text = text.strip_prefix("async ").unwrap_or(text);
                text.starts_with("def ") || text.starts_with("class ")
            })
            .map_or(self.first, |(number, _)| number)
    }

    /// The decorator lines the listing opens with, each without its indentation, up to the line
    /// that declares the object.
    pub(super) fn decorators(&self) -> Vec<String> {
        self.lines
            .iter()
            .map(|line| line.trim())
            .skip_while(|line| line.is_empty())
            .take_while(|line| line.starts_with('@'))
            .map(String::from)
            .collect()
    }

    /// The header of the class this listing declares, from `class` to the colon that ends it, with
    /// its spaces removed, such as `classTyped(TypedDict,total=False):`. None when no line opens a
    /// class.
    pub(super) fn class_header(&self) -> Option<String> {
        let mut lines = self
            .lines
            .iter()
            .map(|line| line.split('#').next().unwrap_or(line).trim())
            .skip_while(|line| !line.starts_with("class "));
        let mut header = String::new();
        loop {
            let line = lines.next()?;
            header.extend(line.split_whitespace());
            if line.ends_with(':') {
                return Some(header);
            }
        }
    }

    /// The indentation of the first line, in spaces.
    pub(super) fn indent(&self) -> usize {
        self.lines.first().map_or(0, |line| Self::indent_of(line))
    }

    /// The leading spaces and tabs of a line.
    fn indent_of(line: &str) -> usize {
        line.len() - line.trim_start().len()
    }

    /// The lines indented by exactly `indent` that do not start inside a docstring, each with its
    /// number and its text without the indentation.
    fn statements(&self, indent: usize) -> Vec<(u32, &str)> {
        let mut in_string = false;
        let mut found = vec![];
        for (number, line) in (self.first..).zip(&self.lines) {
            let quotes = line.matches("\"\"\"").count() + line.matches("'''").count();
            if !in_string && !line.trim().is_empty() && Self::indent_of(line) == indent {
                found.push((number, line.trim()));
            }
            in_string ^= quotes % 2 == 1;
        }
        found
    }

    /// The line that assigns or annotates `name` at `indent`. None when no line does, or when
    /// several do, since the page does not say which of them is the declaration.
    pub(super) fn variable(&self, name: &str, indent: usize) -> Option<u32> {
        let declares = |text: &str| {
            text.strip_prefix(name).is_some_and(|rest| {
                let rest = rest.trim_start();
                rest.starts_with(':') && !rest.starts_with(":=")
                    || rest.starts_with('=') && !rest.starts_with("==")
            })
        };
        let lines: Vec<u32> = self
            .statements(indent)
            .into_iter()
            .filter_map(|(number, text)| declares(text).then_some(number))
            .collect();
        match lines.as_slice() {
            [only] => Some(*only),
            _ => None,
        }
    }

    /// The line of the `def` of `name` at `indent`, below any decorators it has. A later `def` of the name, such as a property's setter, is not read.
    pub(super) fn function(&self, name: &str, indent: usize) -> Option<u32> {
        for (number, text) in self.statements(indent) {
            let def = text.strip_prefix("async ").unwrap_or(text);
            let named = def
                .strip_prefix("def ")
                .and_then(|rest| rest.trim_start().strip_prefix(name))
                .is_some_and(|rest| rest.trim_start().starts_with(['(', '[']));
            if named {
                return Some(number);
            }
        }
        None
    }
}

#[cfg(test)]
#[path = "listing.test.rs"]
mod tests;
