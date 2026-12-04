//! The raw YARD fields of a method entry, written into the extension map of its symbol.

use super::Ext;
use crate::base::html::Entry;
use crate::languages::ruby::dump::RbSig;

/// Stores the raw YARD method fields that have no model slot.
pub(crate) fn yard_method_ext(ext: &mut Ext<'_>, m: &Entry<RbSig>) {
    let s = &m.sig;
    ext.add_text("scope", s.scope.word());
    if let Some(v) = s.visibility {
        ext.add_text("visibility", v.word());
    }
    ext.add_text("path", &m.path);
    if let Some(v) = &s.file {
        ext.add_text("file", v);
    }
    if let Some(v) = s.line {
        ext.add_number("line", v);
    }
    if s.explicit {
        ext.add_flag("explicit");
    }
    if s.accessor {
        ext.add_flag("attr");
    }
    ext.add_params(&s.params);
    ext.add_tags(&s.tags);
}
