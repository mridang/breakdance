//! The written type of a property, variable, constant or typealias.

use super::kind::intro_index;
use super::text::{find_top, norm};
use crate::languages::swift::dump::Sym;

/// The type text of a property or variable declaration: what follows the first `:` after the
/// introducer, without a `where` clause, an accessor block or an initial value.
pub(crate) fn property_type(s: &Sym, text: &str) -> Option<String> {
    let idx = intro_index(s)?;
    let intro_end: usize = s.decl[..=idx].iter().map(|f| f.spelling.len()).sum();
    let rest = &text[intro_end..];
    let p = find_top(rest, ":")?;
    let mut ty = rest[p + 1..].trim();
    if let Some(w) = find_top(ty, " where ") {
        ty = ty[..w].trim();
    }
    if let Some(b) = find_top(ty, " {") {
        ty = ty[..b].trim();
    }
    if let Some(b) = find_top(ty, " = ") {
        ty = ty[..b].trim();
    }
    Some(norm(ty))
}
