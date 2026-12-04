//! The body of a declaration, the text between its braces, split into one logical line per member.

/// The text between the braces of a struct, interface or block declaration.
pub struct Body<'a>(pub &'a str);

impl Body<'_> {
    /// The line without its trailing line comment. A `//` inside a struct tag is not a comment.
    pub fn strip_comment(line: &str) -> &str {
        match line.find("//") {
            Some(i) if !line[..i].contains('`') => line[..i].trim(),
            _ => line.trim(),
        }
    }

    /// The body as one logical line per member. A line that opens more brackets than it closes
    /// runs on into the next until they balance, and comment-only lines are dropped.
    pub fn lines(&self) -> Vec<String> {
        let (mut depth, mut out, mut cur) = (0i32, vec![], String::new());
        for line in self.0.lines() {
            let l = Self::strip_comment(line);
            if l.is_empty() {
                continue;
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(l);
            depth += l.matches(['{', '(']).count() as i32;
            depth -= l.matches(['}', ')']).count() as i32;
            if depth <= 0 {
                depth = 0;
                out.push(std::mem::take(&mut cur));
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        out
    }
}
