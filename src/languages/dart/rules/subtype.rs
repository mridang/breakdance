//! The subtype relation over the class hierarchy: the Cozo `subn`, with the builtin ladder on top.

use super::hier::Hier;
use std::collections::BTreeSet;

impl Hier {
    /// Transitive `subn`: declared supertypes plus the builtin ladder, and every other name
    /// below `Object` and `dynamic`.
    pub(super) fn is_subn(&self, a: &str, b: &str) -> bool {
        if a != "dynamic" && self.names.contains(a) && (b == "dynamic" || b == "Object") {
            return true;
        }
        let mut seen = BTreeSet::new();
        let mut stack = self.direct_supers(a);
        while let Some(x) = stack.pop() {
            if x == b {
                return true;
            }
            if seen.insert(x.clone()) {
                stack.extend(self.direct_supers(&x));
            }
        }
        false
    }

    /// The declared supertypes of a name, with the builtin `num` above `int` and `double`.
    fn direct_supers(&self, a: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .edges
            .get(a)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default();
        let builtin = match a {
            "int" | "double" => Some("num"),
            "List" | "Set" => Some("Iterable"),
            _ => None,
        };
        out.extend(builtin.map(str::to_string));
        out
    }
}
