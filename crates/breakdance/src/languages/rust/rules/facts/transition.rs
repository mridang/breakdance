//! A value that changed between the two snapshots, such as a written type or a constant value.

/// A subject's value before and after, when both snapshots record it and the two differ.
pub struct Transition<'a> {
    name: Option<&'a str>,
    from: &'a str,
    to: &'a str,
}

impl<'a> Transition<'a> {
    /// The transition of a value, when both sides record it and it changed. `name` names the
    /// parameter the value belongs to, when there is one.
    pub fn between(
        name: Option<&'a str>,
        from: Option<&'a str>,
        to: Option<&'a str>,
    ) -> Option<Self> {
        match (from, to) {
            (Some(from), Some(to)) if from != to => Some(Self { name, from, to }),
            _ => None,
        }
    }

    /// The value before the change, as the snapshot records it.
    pub fn before(&self) -> &'a str {
        self.from
    }

    /// The value after the change, as the snapshot records it.
    pub fn after(&self) -> &'a str {
        self.to
    }

    /// The words a finding uses for the change, such as `from u32 to u64`.
    pub fn describe(&self) -> String {
        match self.name {
            Some(name) => format!("{name} from {} to {}", self.from, self.to),
            None => format!("from {} to {}", self.from, self.to),
        }
    }
}
