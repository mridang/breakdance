//! Converts YARD type notation into RBS spelling, and finds YARD tags by name.

use crate::languages::ruby::dump::Tag;

/// YARD type notation to RBS spelling.
pub(crate) fn yard_types(types: &[String]) -> String {
    types
        .iter()
        .map(|t| {
            let t = t
                .replace("=>", ",")
                .replace(['<', '{'], "[")
                .replace(['>', '}'], "]");
            if t == "Boolean" {
                "bool".to_string()
            } else {
                t.replace("Boolean", "bool")
            }
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// The first tag named `tag`, optionally for the parameter `name`.
pub(crate) fn find_tag<'a>(tags: &'a [Tag], tag: &str, name: Option<&str>) -> Option<&'a Tag> {
    tags.iter().find(|t| {
        t.tag.as_deref() == Some(tag)
            && name.is_none_or(|n| {
                t.name.as_deref().map(|x| x.trim_start_matches(['*', '&'])) == Some(n)
            })
    })
}

/// The YARD types of the tag `tag` (for `name`), in RBS spelling, or none when it has none.
pub(crate) fn yard_type_of(tags: &[Tag], tag: &str, name: Option<&str>) -> Option<String> {
    let t = find_tag(tags, tag, name)?;
    let ty = t.types.as_ref().filter(|v| !v.is_empty())?;
    Some(yard_types(ty))
}
