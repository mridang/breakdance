//! The kind of a member row on a `dart doc` page, from its section and its arrow mark.

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Member {
    Constructor,
    Method,
    Getter,
    Setter,
    /// A getter and its setter, which the summary row shows as one `↔` property.
    Pair,
    Field,
    Constant,
}

/// The kind of a summary row in section `sec`. A property is read from its arrow mark (`→`
/// read-only,
/// `←` write-only, `↔` a getter and setter pair) and from what its member page declares: a field
/// with the `final` badge stays a field, and a read-only row with no declared getter is a field.
pub(super) fn member_kind(
    sec: &str,
    feats: &[String],
    arrow: Option<char>,
    decl_known: bool,
    declares_get: bool,
) -> Member {
    match sec {
        "constructors" => Member::Constructor,
        "constants" | "values" => Member::Constant,
        s if s.ends_with("properties") => {
            let is_final = feats.iter().any(|f| f == "final");
            if is_final {
                Member::Field
            } else if arrow == Some('\u{2190}') || feats.iter().any(|f| f == "no getter") {
                Member::Setter
            } else if arrow == Some('\u{2194}') {
                if declares_get {
                    Member::Pair
                } else {
                    Member::Field
                }
            } else if arrow == Some('\u{2192}') && (!decl_known || declares_get) {
                Member::Getter
            } else {
                Member::Field
            }
        }
        _ => Member::Method,
    }
}
