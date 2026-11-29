//! Reads a method heading's parameter list and its source location, in YARD's spelling.

use super::helpers::sel;
use crate::ruby::dump::YParam;
use crate::ruby::text::matching;
use crate::ruby::text::split_top;
use scraper::ElementRef;

/// True when the text is a non-empty run of letters, digits and underscores.
pub(crate) fn is_word(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// One entry of a heading's parameter list, in YARD's spelling: `*rest`, `**opts`, `&blk`,
/// `times:` (keyword, with its default) and `loud` (with its default).
pub(crate) fn yparam(p: &str) -> YParam {
    let p = p.trim();
    if p.starts_with(['&', '*']) {
        return YParam {
            name: p.to_string(),
            default: None,
        };
    }
    if let Some((left, right)) = p.split_once('=')
        && is_word(left.trim())
    {
        return YParam {
            name: left.trim().to_string(),
            default: Some(right.trim().to_string()),
        };
    }
    if let Some((left, right)) = p.split_once(':')
        && is_word(left.trim())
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

/// The parameters of a heading: `rest` is what follows the name, `(a, b = 1)  ⇒ Type`.
pub(crate) fn heading_params(rest: &str) -> Vec<YParam> {
    let rest = rest.trim_start();
    if !rest.starts_with('(') {
        return vec![];
    }
    let Some(close) = matching(rest, 0) else {
        return vec![];
    };
    split_top(&rest[1..close], ',')
        .iter()
        .map(|p| yparam(p))
        .collect()
}

/// File and line from `# File 'lib/x.rb', line 12`.
pub(crate) fn source_at(table: ElementRef) -> (Option<String>, Option<u64>) {
    let info = table
        .select(&sel(".info.file"))
        .next()
        .map(|e| e.text().collect::<String>())
        .unwrap_or_default();
    let file = info
        .split_once("File '")
        .and_then(|(_, r)| r.split_once('\''))
        .map(|(f, _)| f.to_string());
    let line = info
        .rsplit_once("line ")
        .and_then(|(_, n)| n.trim().parse::<u64>().ok());
    (file, line)
}
