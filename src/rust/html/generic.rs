//! One declared generic parameter of an item, method or impl: its name, bounds and default.

use super::text::Text;

pub(crate) struct Generic {
    pub(crate) name: String,
    pub(crate) bounds: Vec<String>,
    pub(crate) default: Option<String>,
    /// The type of a const parameter.
    pub(crate) konst: Option<String>,
}

impl Generic {
    /// The names of the parameters, in order.
    pub(crate) fn names(gens: &[Generic]) -> Vec<String> {
        gens.iter().map(|g| g.name.clone()).collect()
    }

    /// The parameters written between `<` and `>`, in order.
    pub(crate) fn list(inner: &str) -> Vec<Generic> {
        Text(inner)
            .split_top(',')
            .iter()
            .map(|p| Self::parse(p))
            .collect()
    }

    /// Reads one parameter: `const N: usize = 3`, a lifetime, or `T: Bound = Default`.
    fn parse(p: &str) -> Generic {
        if let Some(rest) = p.strip_prefix("const ") {
            let (name, ty) = Text(rest)
                .split_colon()
                .unwrap_or_else(|| (rest.trim().to_string(), String::new()));
            let ty = ty.split(" = ").next().unwrap_or("").to_string();
            return Generic {
                name,
                bounds: vec![],
                default: None,
                konst: Some(ty),
            };
        }
        if p.starts_with('\'') {
            let name = p
                .split(|c: char| c == ':' || c.is_whitespace())
                .next()
                .unwrap_or("")
                .to_string();
            return Generic {
                name,
                bounds: vec![],
                default: None,
                konst: None,
            };
        }
        let (head, default) = match Text(p).find_top(" = ") {
            Some(i) => (p[..i].to_string(), Some(p[i + 3..].trim().to_string())),
            None => (p.to_string(), None),
        };
        let (name, bounds) = match Text(&head).split_colon() {
            Some((n, b)) => (n, Text(&b).split_top('+')),
            None => (head.trim().to_string(), vec![]),
        };
        Generic {
            name,
            bounds,
            default,
            konst: None,
        }
    }

    /// The `<...>` after an item name, and what follows it.
    pub(crate) fn leading(s: &str) -> (Vec<Generic>, &str) {
        let s = s.trim_start();
        if !s.starts_with('<') {
            return (vec![], s);
        }
        match Text(s).matching(0) {
            Some(close) => (Self::list(&s[1..close]), &s[close + 1..]),
            None => (vec![], s),
        }
    }
}
