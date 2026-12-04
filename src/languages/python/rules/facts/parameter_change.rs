//! The parameter lists of an old and a new function, and the details a parameter rule reports.

use super::member_pair::MemberPair;
use super::parameters::Parameters;
use anyhow::Result;
use rusqlite::Connection;

/// The parameter lists of a function pair. Each method returns one detail per parameter the rule
/// reports: a name, or `name: old -> new`.
pub struct ParameterChange {
    old: Parameters,
    new: Parameters,
}

impl ParameterChange {
    /// Loads the parameter lists of both functions of a pair.
    pub fn load(conn: &Connection, pair: &MemberPair<'_>) -> Result<Self> {
        Ok(ParameterChange {
            old: Parameters::load(conn, pair.old.id)?,
            new: Parameters::load(conn, pair.new.id)?,
        })
    }

    /// Old parameters that are gone and that no `*args` or `**kwargs` of the new one absorbs.
    pub fn removed(&self) -> Vec<String> {
        self.old
            .all()
            .iter()
            .filter(|o| self.new.named(&o.name).next().is_none())
            .filter(|o| !self.new.absorbs(o))
            .map(|o| o.name.clone())
            .collect()
    }

    /// Positional parameters whose index changed.
    pub fn moved(&self) -> Vec<String> {
        self.old
            .all()
            .iter()
            .filter(|o| o.is_positional_arg())
            .flat_map(|o| {
                self.new
                    .named(&o.name)
                    .filter(|n| n.is_positional_arg())
                    .filter(move |n| o.position != n.position)
                    .map(move |n| format!("{}: position {} -> {}", o.name, o.position, n.position))
            })
            .collect()
    }

    /// Parameters whose kind changed in one of Griffe's incompatible directions.
    pub fn kind_changed(&self) -> Vec<String> {
        let args = self.new.has_variadic();
        let kwargs = self.new.has_keyword_variadic();
        self.old
            .all()
            .iter()
            .flat_map(|o| {
                self.new
                    .named(&o.name)
                    .filter(move |n| {
                        o.kind_name() != n.kind_name()
                            && o.is_incompatible_kind_change(n, args, kwargs)
                    })
                    .map(move |n| format!("{}: {} -> {}", o.name, o.kind_name(), n.kind_name()))
            })
            .collect()
    }

    /// Optional in the old function, required in the new one.
    pub fn became_required(&self) -> Vec<String> {
        self.old
            .all()
            .iter()
            .filter(|o| o.optional)
            .filter(|o| self.new.named(&o.name).any(|n| !n.optional))
            .map(|o| o.name.clone())
            .collect()
    }

    /// Optional in both, neither variadic, with a different default text.
    pub fn default_changed(&self) -> Vec<String> {
        self.old
            .all()
            .iter()
            .filter(|o| o.optional && !o.is_any_variadic())
            .flat_map(|o| {
                self.new
                    .named(&o.name)
                    .filter(|n| n.optional && !n.is_any_variadic())
                    .filter(move |n| o.default != n.default)
                    .map(move |n| {
                        format!(
                            "{}: {} -> {}",
                            o.name,
                            o.default.as_deref().unwrap_or(""),
                            n.default.as_deref().unwrap_or("")
                        )
                    })
            })
            .collect()
    }

    /// Annotated in both with different annotation text.
    pub fn type_changed(&self) -> Vec<String> {
        self.old
            .all()
            .iter()
            .flat_map(|o| {
                self.new
                    .named(&o.name)
                    .filter_map(move |n| o.annotation_change(n))
            })
            .collect()
    }

    /// Required new parameters whose name did not exist before.
    pub fn added_required(&self) -> Vec<String> {
        self.new
            .all()
            .iter()
            .filter(|n| !n.optional)
            .filter(|n| self.old.named(&n.name).next().is_none())
            .map(|n| n.name.clone())
            .collect()
    }
}
