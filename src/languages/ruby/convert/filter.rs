//! Maps YARD visibility words to the model, and drops spec, test and vendor files as noise.

use crate::languages::ruby::text::strip_abs;
use crate::model::Visibility;

/// Maps a YARD visibility word to the model visibility.
pub(crate) fn vis(s: Option<&str>) -> Visibility {
    match s {
        Some("public") => Visibility::Public,
        Some("protected") => Visibility::Protected,
        Some("private") => Visibility::Private,
        _ => Visibility::Unknown,
    }
}

/// True for spec, test and vendor files, and for the RSpec and Minitest namespaces.
pub(crate) fn noisy(file: &str, name: &str) -> bool {
    let f = file.trim_start_matches("./");
    [
        "spec",
        "test",
        "vendor",
        "sig/spec",
        "sig/test",
        "sig/vendor",
    ]
    .iter()
    .any(|d| f.starts_with(&format!("{d}/")) || f.contains(&format!("/{d}/")))
        || matches!(
            strip_abs(name).split("::").next(),
            Some("RSpec" | "Minitest")
        )
}
