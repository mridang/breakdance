//! Reads the source location of a TypeDoc HTML page from its source aside.

use super::*;

/// `Defined in index.ts:9` from a `aside.tsd-sources` list.
pub(crate) fn location_of(aside: ElementRef) -> Option<Location> {
    children(aside, "ul")
        .into_iter()
        .flat_map(|ul| children(ul, "li"))
        .find_map(|li| {
            let text = Source::Text.read(li);
            let rest = text.strip_prefix("Defined in ")?;
            let (file, line) = rest.rsplit_once(':')?;
            Some(Location {
                file: file.trim().replace('\\', "/"),
                line: line.trim().parse().ok()?,
            })
        })
}
