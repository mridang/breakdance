//! The availability rule: a public symbol is offered on fewer platform versions than before.

use super::prelude::*;

/// AVAILABILITY_RAISED catches a public symbol whose platform availability gets narrower: the
/// version it starts at is later, it is marked unavailable on a platform, or a platform it was
/// offered on is gone.
///
/// Old: `@available(macOS 14, *) func open()`. New: `@available(macOS 15, *) func open()`. A
/// caller that targets macOS 14 can no longer call it.
///
/// It breaks users because code that targets the dropped versions or platform stops compiling.
/// Exceptions: an earlier start version, a platform the symbol gains, and a symbol that is not
/// public on both sides are not reported. The page lists the platforms of the symbol and, when it
/// writes no `@available`, those of its module, so a raised minimum of the package shows here too.
pub struct AvailabilityRaised;

impl Compare for AvailabilityRaised {
    const SPEC: RuleSpec = RuleSpec {
        id: "AVAILABILITY_RAISED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "public {symbol} is offered on fewer platform versions",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            let new = pair.new.platforms();
            pair.old
                .platforms()
                .into_iter()
                .filter_map(|was| {
                    let from = was.introduced?;
                    let now = new.iter().find(|p| p.name == was.name);
                    let after = match now {
                        None => format!("not offered on {}", was.name),
                        Some(now) => match now.introduced {
                            Some(to) if to <= from => return None,
                            _ => now.describe(),
                        },
                    };
                    Some(Hit::at(pair.new).change(was.describe(), after))
                })
                .collect::<Vec<_>>()
        })
    }
}
