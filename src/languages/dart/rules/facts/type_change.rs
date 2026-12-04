//! Written Dart type texts, and the grading of a change between an old and a new text.

use super::hier::Hier;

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
    pub fn is_record(text: &str) -> bool {
        text.trim_start().starts_with('(')
    }

    /// A type text that mentions `dynamic`.
    pub fn mentions_dynamic(text: &str) -> bool {
        text.contains("dynamic")
    }
}

/// One type before and after a change, graded against the class hierarchy.
pub struct TypeChange<'a> {
    old: &'a str,
    new: &'a str,
}

impl<'a> TypeChange<'a> {
    /// Pairs the written type of the old snapshot with the one of the new snapshot.
    pub fn new(old: &'a str, new: &'a str) -> Self {
        TypeChange { old, new }
    }

    /// True when either side is a record type.
    pub fn involves_record(&self) -> bool {
        TypeText::is_record(self.old) || TypeText::is_record(self.new)
    }

    /// True when either side mentions `dynamic`.
    pub fn involves_dynamic(&self) -> bool {
        TypeText::mentions_dynamic(self.old) || TypeText::mentions_dynamic(self.new)
    }

    /// True when the snapshot cannot settle the change: a function type, or a name that is neither
    /// a builtin nor a class declared in either snapshot (a type parameter, an external type).
    pub fn is_undecided(&self, hier: &Hier) -> bool {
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
        a != b && !(hier.knows(&a) && hier.knows(&b))
    }

    /// A value of the old type may be passed where the new type is expected (a parameter, or a
    /// field written to).
    pub fn accepted_as_argument(&self, hier: &Hier) -> bool {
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
        on == nn || hier.is_subtype(&on, &nn)
    }

    /// A value read where the old type was declared is still accepted as the new type (a return,
    /// or a field read).
    pub fn accepted_as_read(&self, hier: &Hier) -> bool {
        let (on, nn) = (
            TypeText::simple_name(self.old),
            TypeText::simple_name(self.new),
        );
        if on == "dynamic" && nn != "dynamic" {
            return true;
        }
        if TypeText::admits_null(self.new) && !TypeText::admits_null(self.old) {
            return false;
        }
        on == nn || hier.is_subtype(&nn, &on)
    }

    /// A read of the type breaks: records are breaking; otherwise the readers must still accept
    /// the value.
    pub fn breaks_readers(&self, hier: &Hier) -> bool {
        self.involves_record() || (!self.is_undecided(hier) && !self.accepted_as_read(hier))
    }

    /// A parameter whose type changed breaks: records are breaking; otherwise the old values must
    /// still be accepted as the new type. A `dynamic` side is never graded.
    pub fn breaks_argument(&self, hier: &Hier) -> bool {
        if self.involves_dynamic() {
            return false;
        }
        self.involves_record() || (!self.is_undecided(hier) && !self.accepted_as_argument(hier))
    }

    /// A writable field whose type changed breaks: it is read and written, so both directions
    /// must hold. A `dynamic` side is never graded.
    pub fn breaks_field(&self, hier: &Hier) -> bool {
        if self.involves_record() {
            return true;
        }
        !self.involves_dynamic()
            && !self.is_undecided(hier)
            && !(self.accepted_as_argument(hier) && self.accepted_as_read(hier))
    }
}
