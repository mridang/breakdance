//! The PHP rule ENUM_BACKING_TYPE_CHANGED: A backed enum's backing type changes or is dropped.

use super::prelude::*;

/// A backed enum's backing type changes, or the enum stops being backed.
///
/// Example: `enum Level: string` becomes `enum Level: int`.
///
/// Breaks users because the type of the enum's `value` property changes, and `from()` and
/// `tryFrom()` take and give the other type. Dropping the backing type removes them.
///
/// Exceptions: an enum that was not backed and now is gains members and loses none, so it is not
/// reported.
pub struct EnumBackingTypeChanged;

impl EnumBackingTypeChanged {
    /// The backing type an enum symbol records, as the page's header shows it.
    fn backing(symbol: &Symbol) -> Option<String> {
        let text = symbol.shape().attribute("ext.backingType")?;
        let backing = serde_json::from_str::<String>(text).ok()?;
        let backing = backing.trim();
        (!backing.is_empty()).then(|| backing.trim_start_matches('\\').to_string())
    }
}

impl Compare for EnumBackingTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_BACKING_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "enum {symbol} backing type changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).hits(|pair| {
            let old = Self::backing(pair.old)?;
            let new = Self::backing(pair.new);
            let kept = PhpChange::stays(pair, SymbolKind::Enum);
            let after = new.clone().unwrap_or_default();
            (kept && !old.eq_ignore_ascii_case(&after)).then(|| {
                let shown = new.as_deref().unwrap_or("none");
                Graded::new(format!("{old} -> {shown}"))
                    .change(old.clone(), PhpChange::absent(&after).to_string())
            })
        })
    }
}
