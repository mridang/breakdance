//! The parameter list of a method heading, in YARD's spelling.

use crate::languages::ruby::dump::YParam;
use crate::languages::ruby::text::{matching, split_top};

/// The text after a method's name, which holds its parameter list when it starts with `(`.
pub(crate) struct ParamList<'a>(&'a str);

impl<'a> ParamList<'a> {
    /// Wraps the text that follows the name in a heading.
    pub(crate) fn new(rest: &'a str) -> Self {
        Self(rest)
    }

    /// The parameters in the list, in order: `(a, b = 1)` gives `a` and `b` with its default.
    /// Text with no parameter list gives none.
    pub(crate) fn params(&self) -> Vec<YParam> {
        let rest = self.0.trim_start();
        if !rest.starts_with('(') {
            return vec![];
        }
        let Some(close) = matching(rest, 0) else {
            return vec![];
        };
        split_top(&rest[1..close], ',')
            .iter()
            .map(|p| Self::param(p))
            .collect()
    }

    /// One parameter in YARD's spelling: `*rest`, `**opts` and `&blk` keep their prefix; `times:`
    /// is a keyword with its default; `loud = false` is a positional with its default.
    fn param(text: &str) -> YParam {
        let p = text.trim();
        if p.starts_with(['&', '*']) {
            return YParam {
                name: p.to_string(),
                default: None,
            };
        }
        if let Some((left, right)) = p.split_once('=')
            && Self::is_word(left.trim())
        {
            return YParam {
                name: left.trim().to_string(),
                default: Some(right.trim().to_string()),
            };
        }
        if let Some((left, right)) = p.split_once(':')
            && Self::is_word(left.trim())
        {
            let right = right.trim();
            return YParam {
                name: format!("{}:", left.trim()),
                default: (!right.is_empty()).then(|| right.to_string()),
            };
        }
        YParam {
            name: p.to_string(),
            default: None,
        }
    }

    /// True when the text is a non-empty run of letters, digits and underscores.
    fn is_word(s: &str) -> bool {
        !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_')
    }
}

#[cfg(test)]
#[path = "param_list.test.rs"]
mod tests;
