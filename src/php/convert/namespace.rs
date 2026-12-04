//! Namespaces: the namespace of one class name, and the common namespace of a set of names.

/// The namespace part of a fully qualified name, borrowed from the name.
pub(crate) struct Namespace<'a>(&'a str);

impl<'a> Namespace<'a> {
    /// The namespace of a fully qualified class name, or the empty string at the top level.
    pub(crate) fn of(fqcn: &'a str) -> Self {
        Self(fqcn.rsplit_once('\\').map_or("", |(n, _)| n))
    }

    pub(crate) fn as_str(&self) -> &'a str {
        self.0
    }

    /// The longest namespace prefix shared by all the given class names, used as the package name.
    pub(crate) fn common(names: &[&str]) -> String {
        let mut it = names.iter().map(|n| {
            Namespace::of(n)
                .as_str()
                .split('\\')
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
        });
        let Some(mut prefix) = it.next() else {
            return String::new();
        };
        for segs in it {
            let n = prefix
                .iter()
                .zip(segs.iter())
                .take_while(|(a, b)| a == b)
                .count();
            prefix.truncate(n);
        }
        prefix.join("\\")
    }
}
