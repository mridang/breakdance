//! Reads the deprecation of an object from the Sphinx `.. deprecated::` directive in its docstring.
//! Decorators are not on the page, so `@deprecated(...)` cannot be read.

use crate::languages::python::html::Object;
use crate::model::Deprecation;

impl Object {
    /// The deprecation the docstring's `.. deprecated::` directive declares, if it has one.
    pub(super) fn deprecation(&self) -> Option<Deprecation> {
        let mut lines = self.docs.as_deref()?.lines();
        while let Some(l) = lines.next() {
            if let Some(rest) = l.trim().strip_prefix(".. deprecated::") {
                let since = rest.trim();
                let msg: Vec<&str> = lines
                    .by_ref()
                    .take_while(|l| !l.trim().is_empty())
                    .map(str::trim)
                    .collect();
                return Some(Deprecation {
                    message: if msg.is_empty() {
                        None
                    } else {
                        Some(msg.join(" "))
                    },
                    since: if since.is_empty() {
                        None
                    } else {
                        Some(since.to_string())
                    },
                    for_removal: false,
                });
            }
        }
        None
    }
}
