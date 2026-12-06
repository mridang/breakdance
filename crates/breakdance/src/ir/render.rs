//! Fills the `{name}` placeholders of a rule's message template.

/// Replaces `{name}` placeholders in a template. Unknown placeholders are left as written.
pub fn render(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (name, value) in vars {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_fills_known_placeholders_and_keeps_unknown_ones() {
        let text = render(
            "public {kind} {symbol} was removed {other}",
            &[("kind", "Function"), ("symbol", "p.f")],
        );
        assert_eq!(text, "public Function p.f was removed {other}");
    }
}
