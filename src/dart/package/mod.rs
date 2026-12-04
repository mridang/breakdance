//! The typed model of one `dart doc` package: the entries the HTML readers produce, filed into the
//! sections of the package and the member sources its member pages declare. The symbol builder
//! reads this model; nothing in it is untyped.

mod attaching;
mod ctor;
mod decl_source;
mod filing;
mod flags;
mod kind;
mod member_sources;
mod package;
mod param;
mod param_kind;
mod sig;
mod stub;
mod supertypes;
mod type_param;

pub(crate) use ctor::Ctor;
pub(crate) use decl_source::DeclSource;
pub(crate) use flags::Flags;
pub(crate) use kind::Kind;
pub(crate) use member_sources::MemberSources;
pub(crate) use package::Package;
pub(crate) use param::Param;
pub(crate) use param_kind::ParamKind;
pub(crate) use sig::Sig;
pub(crate) use stub::Stub;
pub(crate) use supertypes::Supertypes;
pub(crate) use type_param::TypeParam;
