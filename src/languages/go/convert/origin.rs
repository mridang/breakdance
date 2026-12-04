//! Decides where a referenced type comes from: this module, an external module, the standard
//! library or the predeclared set.

use super::context::ConvertContext;
use crate::languages::go::predeclared::PREDECLARED;
use crate::model::*;

/// Sets the origin of a type reference and links it to a known symbol when it belongs to this
/// module.
pub fn classify(cx: &ConvertContext<'_>, run: &str, t: &mut TypeRef) {
    let Some(i) = run.rfind('.') else {
        if PREDECLARED.contains(&run) {
            t.origin = Origin::Builtin;
        }
        return;
    };
    let (path, name) = (&run[..i], &run[i + 1..]);
    let internal = !cx.module.is_empty()
        && (path == cx.module
            || path
                .strip_prefix(cx.module)
                .is_some_and(|r| r.starts_with('/')));
    let dotted = path.split('/').next().is_some_and(|f| f.contains('.'));
    if internal {
        t.origin = Origin::Internal;
        let id = format!("{path}.{name}");
        if cx.known.contains(&id) {
            t.target = Some(id);
        }
    } else {
        t.origin = if dotted {
            Origin::External
        } else {
            Origin::Builtin
        };
    }
}
