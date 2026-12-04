//! A type link on a dartdoc page: the type its `href` names and the library that declares it.

use super::context::Context;

/// The type a link names, and the library it is declared in.
pub(crate) struct Link {
    pub(crate) name: String,
    pub(crate) lib: String,
}

impl Link {
    const KINDS: [&'static str; 6] = [
        "class",
        "enum",
        "mixin",
        "extension",
        "extension-type",
        "typedef",
    ];

    /// The type an `href` names. Classes, mixins and extension types are `Name-kind.html`; enums,
    /// extensions and typedefs are a bare `Name.html`, which is a type only in a library directory
    /// (or `dart:`), never in a member's directory (`Repo/find.html`).
    pub(crate) fn parse(href: &str, cx: &Context) -> Option<Self> {
        let path = href.split(['#', '?']).next()?;
        let segs: Vec<&str> = path.split('/').collect();
        let file = segs.last()?.strip_suffix(".html")?;
        let dir = *segs.get(segs.len().checked_sub(2)?)?;
        let external = path.starts_with("http://") || path.starts_with("https://");
        let name = match file.split_once('-') {
            Some((name, kind)) => {
                if !Self::KINDS.contains(&kind) {
                    return None;
                }
                name
            }
            None => {
                let in_lib = cx.libs.contains_key(dir) || dir.starts_with("dart-");
                if !in_lib || (external && !dir.starts_with("dart-")) {
                    return None;
                }
                file
            }
        };
        let lib = if external {
            if let Some(core) = dir.strip_prefix("dart-") {
                format!("dart:{core}")
            } else {
                let rest = path.split("/documentation/").nth(1)?;
                let pkg = rest.split('/').next()?;
                format!("package:{pkg}/{dir}.dart")
            }
        } else if let Some(own) = cx.libs.get(dir) {
            own.clone()
        } else {
            format!("package:{dir}/{dir}.dart")
        };
        Some(Self {
            name: name.to_string(),
            lib,
        })
    }
}
