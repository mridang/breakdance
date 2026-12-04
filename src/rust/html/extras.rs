//! The Rust-only facts a symbol carries, held as typed fields until the symbol is finished.

use super::impl_scope::ImplScope;
use super::self_param::SelfParam;
use super::stripped::Stripped;
use super::trait_impl::TraitImpl;

/// What the rendered HTML cannot give. Recorded on the crate root as `ext["html_gaps"]`.
pub(crate) const HTML_GAPS: &[&str] = &[
    "doc(hidden) items are not rendered",
    "derives appear as plain trait implementations with no derive marker",
    "trait implementations of a local trait for foreign types are only in the trait's JavaScript \
    data",
    "cfg features appear only as the rendered portability note (ext portability)",
    "`pub use x as _` re-exports are not rendered",
];

/// Rust-specific facts with no slot in the shared model. `ext` in `ext.rs` turns them into the
/// symbol's extras; a field left at its default adds nothing.
#[derive(Default)]
pub(crate) struct Extras {
    pub(crate) portability: Option<String>,
    pub(crate) stripped: Stripped,
    pub(crate) self_param: Option<SelfParam>,
    /// The impl block a member belongs to.
    pub(crate) impl_scope: Option<ImplScope>,
    pub(crate) trait_impls: Vec<TraitImpl>,
    pub(crate) auto_traits: Vec<String>,
    pub(crate) blanket_impls: Vec<String>,
    /// Const parameter names with their types, in declaration order.
    pub(crate) const_params: Vec<(String, String)>,
    /// Where-clause predicates that no declared parameter takes.
    pub(crate) where_rest: Vec<String>,
    /// Associated type bounds; present (even empty) once the declaration has a `:`.
    pub(crate) assoc_bounds: Option<Vec<String>>,
    pub(crate) struct_kind: Option<&'static str>,
    pub(crate) dyn_compatible: Option<bool>,
    pub(crate) crate_version: Option<String>,
    /// Set on the crate root only: the list of what the HTML cannot give.
    pub(crate) html_gaps: bool,
    pub(crate) rust_kind: Option<&'static str>,
    pub(crate) reexport_of: Option<String>,
    pub(crate) reexported_as: Vec<String>,
}
