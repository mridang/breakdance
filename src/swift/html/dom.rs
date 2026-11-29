//! Reading the rendered DOM: selectors, text, links, declaration fragments and platform badges.

use crate::swift::convert::norm;
use scraper::{ElementRef, Selector};
use serde_json::{Value, json};

/// Compiles a selector that is known to be valid.
pub(super) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

/// The normalised text of an element.
pub(super) fn text_of(e: ElementRef) -> String {
    norm(&e.text().collect::<String>())
}

/// Lowercase path below `documentation/` for a DocC URL or href (percent-decoded).
pub(super) fn url_key(url: &str) -> Option<String> {
    let (_, tail) = url.split_once("/documentation/")?;
    let tail = tail.split(['?', '#']).next().unwrap_or(tail);
    Some(pct_decode(tail.trim_matches('/')).to_lowercase())
}

/// Decodes `%XX` escapes. A malformed escape is kept as written.
fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%' && i + 2 < b.len())
            .then(|| std::str::from_utf8(&b[i + 1..i + 3]).ok())
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(v) => {
                out.push(v);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `macOS 12.0+` becomes an availability entry with the introduced version; anything else is
/// skipped.
pub(super) fn platform(text: &str) -> Option<Value> {
    let (domain, rest) = text.split_once(' ')?;
    let version: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let mut parts = version.split('.').map(|p| p.parse::<u64>().ok());
    let major = parts.next()??;
    let minor = parts.next().flatten().unwrap_or(0);
    Some(json!({"domain": domain, "introduced": {"major": major, "minor": minor}}))
}
