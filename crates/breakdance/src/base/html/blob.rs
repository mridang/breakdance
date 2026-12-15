//! A source link into a forge, `…/blob/<ref>/<path>#L<line>`. Its path starts at the repository
//! root, whatever folder the documentation tool ran in, so every reader that has one reports it.

use crate::model::Location;

/// The file and first line a blob link names. The ref is taken to be one path segment, except
/// for a Go submodule tag such as `sub/v1.2.3`. None for a link of another form.
pub fn blob_location(href: &str) -> Option<Location> {
    let (_, rest) = href.split_once("/blob/")?;
    let (head, rest) = rest.split_once('/')?;
    let (path, fragment) = rest.split_once('#').unwrap_or((rest, ""));
    let path = path.split('?').next().unwrap_or(path).trim_end_matches('/');
    let segments: Vec<&str> = path.split('/').collect();
    let file = segments[tag_end(head, &segments)..].join("/");
    let line = fragment
        .strip_prefix('L')
        .and_then(|l| l.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|digits| digits.parse().ok())
        .filter(|line| *line > 0);
    (!file.is_empty()).then_some(Location {
        linked: true,
        file,
        line,
    })
}

/// How many leading segments still belong to the ref: those up to the version of a submodule
/// tag, which is followed by the folder the tag names, `sub/v1.2.3/sub/…`.
fn tag_end(head: &str, segments: &[&str]) -> usize {
    let version = segments.iter().position(|segment| is_version(segment));
    let tagged = version.filter(|&at| {
        let folder: Vec<&str> = std::iter::once(head)
            .chain(segments[..at].iter().copied())
            .collect();
        segments[at + 1..].starts_with(&folder)
    });
    tagged.map_or(0, |at| at + 1)
}

/// Whether the segment is a whole version tag, `v1.2.3`.
fn is_version(segment: &str) -> bool {
    let number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    segment.strip_prefix('v').is_some_and(|version| {
        let parts: Vec<&str> = version.split('.').collect();
        parts.len() == 3 && parts.into_iter().all(number)
    })
}

#[cfg(test)]
#[path = "blob.test.rs"]
mod tests;
