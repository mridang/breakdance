//! Written Dart type texts, and the grading of a change between an old and a new text.

use super::hierarchy::Hierarchy;

/// A written Dart type text, such as `List<int>?`.
pub struct TypeText;

impl TypeText {
    /// The simple name of a written type: without a trailing `?` and without generic arguments.
    pub fn simple_name(text: &str) -> String {
        let unmarked = text.strip_suffix('?').unwrap_or(text);
        unmarked.split('<').next().unwrap_or(unmarked).to_string()
    }

    /// A type text that admits null: a trailing `?`, `dynamic` or `Null`.
    pub fn admits_null(text: &str) -> bool {
        text.ends_with('?') || text == "dynamic" || text == "Null"
    }

    /// A record type, written with a leading parenthesis.
    pub(crate) fn is_record(text: &str) -> bool {
        text.trim_start().starts_with('(')
    }

    /// A type text that mentions `dynamic`.
    pub(crate) fn mentions_dynamic(text: &str) -> bool {
        text.contains("dynamic")
    }
}

/// One type before and after a change, graded against the class hierarchy.
pub(crate) struct TypeChange<'a> {
    old: &'a str,
    new: &'a str,
    hierarchy: &'a Hierarchy,
}

impl<'a> TypeChange<'a> {
    /// Pairs the written type of the old snapshot with the one of the new snapshot, graded against
    /// the hierarchy.
    pub(crate) fn new(old: &'a str, new: &'a str, hierarchy: &'a Hierarchy) -> Self {
        TypeChange {
            old,
            new,
            hierarchy,
        }
    }

    /// True when either side is a record type.
    pub(crate) fn involves_record(&self) -> bool {
        TypeText::is_record(self.old) || TypeText::is_record(self.new)
    }

    /// True when either side mentions `dynamic`.
    pub(crate) fn involves_dynamic(&self) -> bool {
        TypeText::mentions_dynamic(self.old) || TypeText::mentions_dynamic(self.new)
    }

    /// True when the snapshot cannot settle the change: a function type, or a name that is neither
    /// a builtin nor a class declared in either snapshot (a type parameter, an external type).
    pub(crate) fn is_undecided(&self) -> bool {
        if [self.old, self.new]
            .iter()
            .any(|t| t.contains("Function") || t.contains("->"))
        {
            return true;
        }
        let (a, b) = (
            TypeText::simple_name(self.old),
            TypeText::simple_name(self.new),
        );
        a != b && !(self.hierarchy.knows(&a) && self.hierarchy.knows(&b))
    }

    /// A value of the old type may be passed where the new type is expected (a parameter, or a
    /// field written to).
    pub(crate) fn accepted_as_argument(&self) -> bool {
        let (on, nn) = (
            TypeText::simple_name(self.old),
            TypeText::simple_name(self.new),
        );
        if nn == "dynamic" {
            return true;
        }
        if self.old == "dynamic" && self.new == "Object?" {
            return true;
        }
        if TypeText::admits_null(self.old) && !TypeText::admits_null(self.new) {
            return false;
        }
        on == nn || self.hierarchy.is_subtype(&on, &nn)
    }

    /// A value read where the old type was declared is still accepted as the new type (a return,
    /// or a field read).
    pub(crate) fn accepted_as_read(&self) -> bool {
        let (on, nn) = (
            TypeText::simple_name(self.old),
            TypeText::simple_name(self.new),
        );
        if on == "dynamic" {
            return nn == "dynamic";
        }
        if TypeText::admits_null(self.new) && !TypeText::admits_null(self.old) {
            return false;
        }
        on == nn || self.hierarchy.is_subtype(&nn, &on)
    }

    /// A read of the type breaks: records are breaking; otherwise the readers must still accept
    /// the value.
    pub(crate) fn breaks_readers(&self) -> bool {
        self.involves_record() || (!self.is_undecided() && !self.accepted_as_read())
    }

    /// A parameter whose type changed breaks: records are breaking; otherwise the old values must
    /// still be accepted as the new type. A `dynamic` side is never graded.
    pub(crate) fn breaks_argument(&self) -> bool {
        if self.involves_dynamic() {
            return false;
        }
        self.involves_record() || (!self.is_undecided() && !self.accepted_as_argument())
    }

    /// A writable field whose type changed breaks: it is read and written, so both directions
    /// must hold. A `dynamic` side is never graded.
    pub(crate) fn breaks_field(&self) -> bool {
        if self.involves_record() {
            return true;
        }
        !(self.involves_dynamic()
            || self.is_undecided()
            || (self.accepted_as_argument() && self.accepted_as_read()))
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "type_change.test.rs"]
mod tests;
