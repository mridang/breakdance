//! The reference, pointer and qualifier words in front of a type, and the generic arguments
//! inside it.

use super::text::Text;

impl<'s> Text<'s> {
    /// The text without the reference, pointer and qualifier words in front of its head type.
    pub(crate) fn unqualified(&self) -> &'s str {
        let mut t = self.0;
        loop {
            let before = t;
            t = t.trim_start();
            if let Some(r) = t.strip_prefix('&').or_else(|| t.strip_prefix('*')) {
                t = r;
            } else if t.starts_with('\'') {
                t = t.split_once(' ').map_or("", |x| x.1);
            }
            for kw in ["mut ", "dyn ", "impl ", "const ", "unsafe "] {
                if let Some(r) = t.strip_prefix(kw) {
                    t = r;
                    break;
                }
            }
            if t == before {
                return t;
            }
        }
    }

    /// The generic arguments (`Option<Box<T>>` gives `Box<T>`), lifetimes dropped. A tuple gives
    /// its elements and an array its element type.
    pub(crate) fn generic_args(&self) -> Vec<String> {
        let s = self.unqualified();
        let (open, array) = if s.starts_with('(') {
            (0, false)
        } else if s.starts_with('[') {
            (0, true)
        } else {
            let n = Text(s).ident_path().len();
            if !s[n..].starts_with('<') {
                return vec![];
            }
            (n, false)
        };
        let Some(close) = Text(s).matching(open) else {
            return vec![];
        };
        let inner = &s[open + 1..close];
        let parts = if array {
            Text(inner).split_top(';').into_iter().take(1).collect()
        } else {
            Text(inner).split_top(',')
        };
        parts.into_iter().filter(|p| !p.starts_with('\'')).collect()
    }
}
