//! Parses displayed C# type text (`Dictionary<string, List<int?>>[]`) into CLR uids.

use super::cursor::Cursor;
use super::keyword::Keyword;
use super::links::Links;

/// Converts one displayed type to its CLR uid form (`{}` for type arguments). Names the page's
/// links resolve are replaced by their uids; names not resolved stay as written.
pub(crate) struct TypeText<'a> {
    cur: Cursor,
    links: &'a Links,
    scope: &'a [String],
}

impl<'a> TypeText<'a> {
    /// The CLR uid of a displayed type. The caller keeps the displayed text for annotation.
    pub(crate) fn uid(text: &str, links: &'a Links, scope: &'a [String]) -> String {
        let mut parser = Self {
            cur: Cursor::new(text),
            links,
            scope,
        };
        parser.parse_type()
    }

    fn parse_type(&mut self) -> String {
        self.cur.skip_while(char::is_whitespace);
        let mut out = if self.cur.peek() == Some('(') {
            self.cur.bump();
            let items = self.parse_list(')');
            if items.len() == 1 {
                items[0].clone()
            } else {
                format!("System.ValueTuple{{{}}}", items.join(","))
            }
        } else {
            let start = self.cur.position();
            self.cur
                .skip_while(|x| x.is_alphanumeric() || matches!(x, '_' | '.' | '@'));
            let ident = self.cur.since(start);
            if ident.is_empty() {
                return String::new();
            }
            let base = match Keyword(&ident).clr() {
                Some(k) => k.to_string(),
                None if self.scope.contains(&ident) => ident,
                None => self.links.get(&ident).map_or(ident, str::to_string),
            };
            if self.cur.peek() == Some('<') {
                self.cur.bump();
                let args = self.parse_list('>');
                let base = if base.contains('`') {
                    base
                } else {
                    format!("{base}`{}", args.len())
                };
                format!("{base}{{{}}}", args.join(","))
            } else {
                base
            }
        };
        while self.cur.peek() == Some('[') {
            while let Some(x) = self.cur.peek() {
                self.cur.bump();
                out.push(x);
                if x == ']' {
                    break;
                }
            }
        }
        out
    }

    /// The types of a comma-separated list, up to the closing character.
    fn parse_list(&mut self, close: char) -> Vec<String> {
        let mut items = vec![];
        loop {
            self.cur.skip_while(char::is_whitespace);
            match self.cur.peek() {
                None => break,
                Some(x) if x == close => {
                    self.cur.bump();
                    break;
                }
                Some(',') => self.cur.bump(),
                Some(_) => {
                    let before = self.cur.position();
                    items.push(self.parse_type());
                    if self.cur.position() == before {
                        self.cur.bump();
                    }
                }
            }
        }
        items
    }
}
