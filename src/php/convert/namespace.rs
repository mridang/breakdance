//! Namespace helpers: the namespace of one class name and the common namespace of the whole input.

/// The namespace part of a fully qualified class name, or the empty string at the top level.
pub(crate) fn ns_of(fqcn: &str) -> &str {
    fqcn.rsplit_once('\\').map_or("", |(n, _)| n)
}

/// The longest namespace prefix shared by all the given class names, used as the package name.
pub(crate) fn common_namespace(names: &[&str]) -> String {
    let mut it = names.iter().map(|n| {
        ns_of(n)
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
