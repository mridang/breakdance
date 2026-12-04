//! The badges of a DocC page: platform availability, the deprecation badge and the requirement
//! badge.

use super::element::Element;
use super::requirement::Requirement;
use crate::languages::swift::dump::{Availability, Version};

/// The badges of one page.
pub(super) struct Badges<'a> {
    root: Element<'a>,
}

impl<'a> Badges<'a> {
    /// The platform availability list.
    const PLATFORM: &'static str = ".availability .platform";
    /// The deprecation badge that follows the title.
    const DEPRECATED: &'static str = ".current ~ .badge-deprecated";
    /// The `Required` or `Optional` badge of a protocol member.
    const REQUIREMENT: &'static str = ".requirement-metadata strong";

    pub(super) fn new(root: Element<'a>) -> Self {
        Self { root }
    }

    /// The platform versions the page lists.
    pub(super) fn platforms(&self) -> Vec<Availability> {
        self.root
            .all(Self::PLATFORM)
            .into_iter()
            .filter_map(|p| Self::platform(&p.text()))
            .collect()
    }

    /// Whether the deprecation badge shows.
    pub(super) fn deprecated(&self) -> bool {
        self.root.first(Self::DEPRECATED).is_some()
    }

    /// The requirement from the `Required` or `Optional` badge.
    pub(super) fn requirement(&self) -> Option<Requirement> {
        self.root
            .first(Self::REQUIREMENT)
            .and_then(|e| Requirement::parse(&e.text()))
    }

    /// `macOS 12.0+` becomes an availability entry with the introduced version; anything else is
    /// skipped.
    fn platform(text: &str) -> Option<Availability> {
        let (domain, rest) = text.split_once(' ')?;
        let version: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let mut parts = version.split('.').map(|p| p.parse::<u64>().ok());
        let major = parts.next()??;
        let minor = parts.next().flatten().unwrap_or(0);
        Some(Availability {
            domain: domain.into(),
            introduced: Some(Version { major, minor }),
            unconditionally_deprecated: false,
        })
    }
}
