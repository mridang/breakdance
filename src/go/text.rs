//! String helpers for splitting and matching Go type text.

/// Splits text on a separator that sits outside any brackets, dropping empty pieces.
pub fn split_top(s: &str, sep: char) -> Vec<String> {
    let (mut depth, mut cur, mut out) = (0i32, String::new(), Vec::new());
    for c in s.chars() {
        match c {
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    out.push(cur.trim().to_string());
    out.retain(|x| !x.is_empty());
    out
}

/// Returns the index of the square bracket that closes the first one in the text, or none if it
/// never closes.
pub fn matching_bracket(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Returns the type parameter names declared on a receiver such as T[K, V], or none without a
/// bracketed list.
pub fn recv_tparams(recv: &str) -> Option<Vec<String>> {
    let open = recv.find('[')?;
    let close = matching_bracket(&recv[open..])?;
    let names = split_top(&recv[open + 1..open + close], ',')
        .iter()
        .filter_map(|a| a.split_whitespace().next().map(String::from))
        .collect();
    Some(names)
}

/// Removes a pointer marker and any type arguments from a receiver, leaving the bare type name.
pub fn strip_recv(recv: &str) -> String {
    let r = recv.trim_start_matches('*');
    match r.find('[') {
        Some(i) => r[..i].to_string(),
        None => r.to_string(),
    }
}
