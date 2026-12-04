//! Where a member sits: in a module, or in a class (and whether that class is an enum).

/// Where a member sits: a module's member, or a class's member (and whether the class is an enum).
#[derive(Clone, Copy)]
pub(super) enum MemberCx {
    Module,
    Class { enum_class: bool },
}
