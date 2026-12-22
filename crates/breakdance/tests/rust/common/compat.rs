//! The rustdoc pages of the `compat` fixture crate before and after changes that keep every caller
//! working, next to the neighbouring changes that break them (generated with `cargo doc --no-deps`
//! from tests/fixtures/rust/compat).

use breakdance::ir::rule::Finding;

/// The pages of the old version of the `compat` crate.
pub const COMPAT_OLD: &[&str] = &[
    include_str!("../../fixtures/rust/compat/old/html/index.html"),
    include_str!("../../fixtures/rust/compat/old/html/constant.BUMP.html"),
    include_str!("../../fixtures/rust/compat/old/html/constant.FLIP.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.lose_send.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.lifetime_and_type.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.narrow_lifetime.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.narrow_str.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.opaque_range.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.opaque_vec.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.renamed.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.tighten_shared.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.widen_lifetime.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.widen_mut.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.widen_send.html"),
    include_str!("../../fixtures/rust/compat/old/html/static.REVERSE.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.Moved.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.RecvB.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.RecvM.html"),
    include_str!("../../fixtures/rust/compat/old/html/trait.Named.html"),
    include_str!("../../fixtures/rust/compat/old/html/trait.Recv.html"),
    include_str!("../../fixtures/rust/compat/old/html/trait.UT.html"),
    include_str!("../../fixtures/rust/compat/old/html/constant.EXPR.html"),
    include_str!("../../fixtures/rust/compat/old/html/constant.SEVEN.html"),
    include_str!("../../fixtures/rust/compat/old/html/constant.SIX.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.GS.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.GT.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.GoneS.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.MovedBare.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.MovedS.html"),
    include_str!("../../fixtures/rust/compat/old/html/type.AP.html"),
    include_str!("../../fixtures/rust/compat/old/html/type.AQ.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.boxed.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.boxed_other.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.Ctor.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.Marker.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.Maker.html"),
    include_str!("../../fixtures/rust/compat/old/html/enum.Disc.html"),
    include_str!("../../fixtures/rust/compat/old/html/enum.DiscShift.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb/index.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb/inl/index.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb/inl/struct.Item.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb/inl/struct.Dropped.html"),
    include_str!("../../fixtures/rust/compat/old/html/constant.GREET.html"),
    include_str!("../../fixtures/rust/compat/old/html/constant.GREET_BYTES.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.unsz.html"),
    include_str!("../../fixtures/rust/compat/old/html/fn.resized.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.SelfP.html"),
    include_str!("../../fixtures/rust/compat/old/html/struct.SelfQ.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/gl/index.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/gl/struct.G1.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/gl/struct.G2.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/gl3/index.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/gl3/struct.H1.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/gl3/struct.H2.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/index.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/oldgone/fn.lost.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/oldgone/index.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/oldmod/fn.inner.html"),
    include_str!("../../fixtures/rust/compat/old/html/nb2/oldmod/index.html"),
];

/// The pages of the new version of the `compat` crate.
pub const COMPAT_NEW: &[&str] = &[
    include_str!("../../fixtures/rust/compat/new/html/index.html"),
    include_str!("../../fixtures/rust/compat/new/html/constant.BUMP.html"),
    include_str!("../../fixtures/rust/compat/new/html/constant.REVERSE.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.lose_send.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.lifetime_and_type.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.narrow_lifetime.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.narrow_str.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.opaque_range.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.opaque_vec.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.renamed_to.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.tighten_shared.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.widen_lifetime.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.widen_mut.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.widen_send.html"),
    include_str!("../../fixtures/rust/compat/new/html/static.FLIP.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.MovedTo.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.RecvB.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.RecvM.html"),
    include_str!("../../fixtures/rust/compat/new/html/trait.Named.html"),
    include_str!("../../fixtures/rust/compat/new/html/trait.Recv.html"),
    include_str!("../../fixtures/rust/compat/new/html/trait.UT.html"),
    include_str!("../../fixtures/rust/compat/new/html/constant.EXPR.html"),
    include_str!("../../fixtures/rust/compat/new/html/constant.SEVEN.html"),
    include_str!("../../fixtures/rust/compat/new/html/constant.SIX.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.GS.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.GT.html"),
    include_str!("../../fixtures/rust/compat/new/html/sub22/index.html"),
    include_str!("../../fixtures/rust/compat/new/html/sub22/struct.MovedS.html"),
    include_str!("../../fixtures/rust/compat/new/html/sub23/index.html"),
    include_str!("../../fixtures/rust/compat/new/html/sub23/struct.MovedBare.html"),
    include_str!("../../fixtures/rust/compat/new/html/type.AP.html"),
    include_str!("../../fixtures/rust/compat/new/html/type.AQ.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.boxed.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.boxed_other.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.Ctor.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.Marker.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.Maker.html"),
    include_str!("../../fixtures/rust/compat/new/html/enum.Disc.html"),
    include_str!("../../fixtures/rust/compat/new/html/enum.DiscShift.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb/index.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb/inl/index.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb/inl/struct.Item.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb/inl/struct.Dropped.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb/struct.Item.html"),
    include_str!("../../fixtures/rust/compat/new/html/constant.GREET.html"),
    include_str!("../../fixtures/rust/compat/new/html/constant.GREET_BYTES.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.unsz.html"),
    include_str!("../../fixtures/rust/compat/new/html/fn.resized.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.SelfP.html"),
    include_str!("../../fixtures/rust/compat/new/html/struct.SelfQ.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/gl/index.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/gl/struct.G1.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/gl/struct.G2.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/gl3/index.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/gl3/struct.H1.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/index.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/newgone/fn.lost.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/newgone/index.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/newmod/fn.inner.html"),
    include_str!("../../fixtures/rust/compat/new/html/nb2/newmod/index.html"),
];

/// Every finding of the Rust rules and the complete comparison between the two versions.
pub fn compat() -> Vec<Finding> {
    super::html_findings(COMPAT_OLD, COMPAT_NEW)
}

/// The symbols the findings of `rule` are about, sorted.
pub fn reported(findings: &[Finding], rule: &str) -> Vec<String> {
    let mut symbols: Vec<String> = findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.symbol.clone())
        .collect();
    symbols.sort();
    symbols
}
