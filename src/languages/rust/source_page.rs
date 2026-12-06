//! A rustdoc source page: the source of one file, with a number on each line. The page is the only
//! HTML that shows an attribute such as `#[must_use]`, which the declaration on the item's page
//! leaves out.

/// The source of one file as its source page shows it.
pub(crate) struct SourcePage {
    /// The file's path relative to the project root, such as `src/lib.rs`.
    file: String,
    /// The text of each line, with the markup removed, in line order from line 1.
    lines: Vec<String>,
}

impl SourcePage {
    /// The source page of a file, when `text` is one. Rustdoc names the file in the page's
    /// description, and numbers each line with an anchor such as `<a href=#7 id=7 ...>7</a>`.
    pub(crate) fn read(text: &str) -> Option<Self> {
        let description =
            text.split_once("<meta name=\"description\" content=\"Source of the Rust file `")?;
        let file = description.1.split_once('`')?.0;
        let lines: Vec<String> = text
            .split("data-nosnippet>")
            .skip(1)
            .map(|rest| {
                let code = rest.split_once("</a>").map_or("", |x| x.1);
                let code = code.split("<a href=#").next().unwrap_or("");
                Self::plain(code)
            })
            .collect();
        (!lines.is_empty()).then(|| Self {
            file: file.to_string(),
            lines,
        })
    }

    /// The text of a line of markup with its tags removed. Every piece after a `<` is a tag and
    /// its text, which follows the `>`.
    fn plain(code: &str) -> String {
        code.split('<')
            .enumerate()
            .map(|(at, piece)| match (at, piece.split_once('>')) {
                (0, _) => piece.to_string(),
                (_, Some((_, text))) => text.to_string(),
                (_, None) => String::new(),
            })
            .collect::<String>()
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&")
            .trim()
            .to_string()
    }

    /// The path of the file this page shows.
    pub(crate) fn file(&self) -> &str {
        &self.file
    }

    /// Whether the item declared on `line` carries `#[must_use]`.
    pub(crate) fn declares_must_use(&self, line: u32) -> bool {
        self.attributes_above(line)
            .iter()
            .any(|attribute| attribute.starts_with("must_use"))
    }

    /// The attributes of the item declared on `line`, each without its `#[` and `]`, in source
    /// order. The attributes sit above the item, with only other attributes, blank lines and
    /// comments between them.
    pub(crate) fn attributes_above(&self, line: u32) -> Vec<String> {
        let item = (line as usize).saturating_sub(1).min(self.lines.len());
        let above: Vec<&String> = self.lines[..item]
            .iter()
            .rev()
            .take_while(|text| text.is_empty() || text.starts_with("#[") || text.starts_with("//"))
            .collect();
        above
            .into_iter()
            .rev()
            .filter_map(|text| text.strip_prefix("#[")?.strip_suffix(']'))
            .map(String::from)
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "source_page.test.rs"]
mod tests;
