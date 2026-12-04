//! Infers a module path from import paths when the dump does not name one.

/// Returns the longest common path prefix of the import paths, trimmed to the module root.
pub fn infer_module(paths: &[&str]) -> String {
    let Some(first) = paths.first() else {
        return String::new();
    };
    let mut common: Vec<&str> = first.split('/').collect();
    for p in &paths[1..] {
        let segs: Vec<&str> = p.split('/').collect();
        let n = common.iter().zip(&segs).take_while(|(a, b)| a == b).count();
        common.truncate(n);
    }
    if common.first().is_some_and(|h| h.contains('.')) && common.len() > 3 {
        let mut n = 3;
        let is_ver = |s: &str| {
            s.len() > 1 && s.starts_with('v') && s[1..].bytes().all(|b| b.is_ascii_digit())
        };
        if is_ver(common[3]) {
            n = 4;
        }
        common.truncate(n);
    }
    common.join("/")
}
