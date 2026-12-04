//! Builds CLR style names from a uid with its type and method parameters.

/// Converts a DocFX uid type reference to CLR text: `{` `}` to `<` `>`, `{T}` to the name `T`,
/// and positional `` `N `` / ``` ``N ``` to the scope's names. The by-ref `@` is dropped.
pub(crate) fn clr_text(uid: &str, tps: &[String], mps: &[String]) -> String {
    let chars: Vec<char> = uid.chars().filter(|c| *c != '@').collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let prev = if i > 0 { chars[i - 1] } else { ' ' };
        if c == '{' && (prev.is_alphanumeric() || matches!(prev, '_' | '.' | '`' | '>')) {
            out.push('<');
        } else if c == '{' {
            let end = chars[i..]
                .iter()
                .position(|&x| x == '}')
                .map_or(chars.len(), |p| i + p);
            let name: String = chars[i + 1..end].iter().collect();
            out.push_str(&positional(&name, tps, mps));
            i = end + 1;
            continue;
        } else if c == '}' {
            out.push('>');
        } else if c == '`' && (i == 0 || matches!(prev, '(' | ',' | '<' | '{' | ' ')) {
            let double = chars.get(i + 1) == Some(&'`');
            let start = if double { i + 2 } else { i + 1 };
            let digits: String = chars[start..]
                .iter()
                .take_while(|x| x.is_ascii_digit())
                .collect();
            let pool = if double { mps } else { tps };
            match digits.parse::<usize>().ok().and_then(|n| pool.get(n)) {
                Some(name) => out.push_str(name),
                None => out.extend(&chars[i..start + digits.len()]),
            }
            i = start + digits.len();
            continue;
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

pub(crate) fn positional(name: &str, tps: &[String], mps: &[String]) -> String {
    let (pool, digits) = if let Some(d) = name.strip_prefix("``") {
        (mps, d)
    } else if let Some(d) = name.strip_prefix('`') {
        (tps, d)
    } else {
        return name.to_string();
    };
    digits
        .parse::<usize>()
        .ok()
        .and_then(|n| pool.get(n).cloned())
        .unwrap_or_else(|| name.to_string())
}
