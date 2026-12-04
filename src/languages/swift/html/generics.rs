//! The generic parameters and `where` clause a declaration writes, read from its text.

use super::declaration::Declaration;
use super::fragment::FragmentKind;
use crate::languages::swift::dump::{GConstraint, GParam, Generics};

impl Declaration {
    /// The generic parameter tokens (`<T, U>`) and the `where` clause, which DocC writes in full
    /// (`where T : Hashable`, `where T == U`). `None` when neither is present.
    pub(super) fn generics(&self) -> Option<Generics> {
        let mut names: Vec<&str> = Vec::new();
        let generic = FragmentKind::GenericParameter.name();
        for f in self.fragments().iter().filter(|f| f.kind == generic) {
            let name = f.spelling.as_str();
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let constraints: Vec<GConstraint> = self
            .text()
            .split_once(" where ")
            .map(|(_, clause)| clause.split(", ").filter_map(GConstraint::parse).collect())
            .unwrap_or_default();
        if names.is_empty() && constraints.is_empty() {
            return None;
        }
        let parameters = names
            .iter()
            .enumerate()
            .map(|(i, n)| GParam {
                name: n.to_string(),
                index: i as u64,
                depth: 0,
            })
            .collect();
        Some(Generics {
            parameters,
            constraints,
        })
    }
}

impl GConstraint {
    /// One requirement of a `where` clause: `T : Hashable` is a conformance, `T == U` a same-type
    /// requirement.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let (kind, lhs, rhs) = match text.split_once(" == ") {
            Some((l, r)) => ("sameType", l, r),
            None => {
                let (l, r) = text.split_once(" : ")?;
                ("conformance", l, r)
            }
        };
        Some(Self {
            kind: kind.into(),
            lhs: lhs.trim().into(),
            rhs: rhs.trim().into(),
        })
    }
}
