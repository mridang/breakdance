//! The Rust breakage rules: one struct per rule, in a file named after its id, each comparing the
//! two snapshots through the shared rules core. The few facts only Rust reads live in `facts`.

mod auto_trait_impl_removed;
mod blanket_impl_added;
mod blanket_impl_removed;
mod constant_value_review;
pub(crate) mod coverage;
mod derive_helper_removed;
mod enum_discriminant_changed;
mod enum_discriminants_undefined;
mod enum_exhaustive_added;
mod enum_nonexhaustive_added;
mod enum_nonexhaustive_removed;
mod enum_variant_added;
mod enum_variant_field_added;
mod export_name_changed;
mod facts;
mod function_abi_changed;
mod function_declaration_added;
mod function_deprecation_added;
mod function_must_use_added;
mod function_unsafe_added;
mod function_unsafe_removed;
mod generic_parameters_changed;
mod impl_associated_type_changed;
mod inherent_method_receiver_changed;
mod member_type_changed;
mod object_declaration_removed;
mod object_kind_changed;
mod object_visibility_narrowed;
mod parameter_declaration_removed;
mod parameter_required_added;
mod parameter_type_changed;
mod parameter_type_widened;
mod reexport_removed;
mod repr_integer_changed;
mod repr_transparent_removed;
mod return_type_changed;
mod struct_exhaustive_added;
mod struct_field_added;
mod struct_kind_changed;
mod struct_opaque_added;
mod target_feature_added;
mod trait_associated_type_added;
mod trait_associated_type_bounds_changed;
mod trait_constant_added;
mod trait_deprecation_added;
mod trait_dyn_removed;
mod trait_method_added;
mod trait_method_receiver_changed;
mod trait_sealed_added;
mod trait_sealed_removed;
mod trait_supertrait_added;
mod trait_supertrait_removed;
mod tuple_struct_field_added;
mod type_copy_added;
mod type_deprecation_added;
mod type_derive_removed;
mod type_lifetime_params_changed;
mod union_declaration_added;
mod variant_deprecation_added;

pub use crate::ir::rules::core::query::shapes::{AttributeQuery, ModifierQuery, RelationQuery};

use crate::ir::rule::Rule;
use auto_trait_impl_removed::AutoTraitImplRemoved;
use blanket_impl_added::BlanketImplAdded;
use blanket_impl_removed::BlanketImplRemoved;
use constant_value_review::ConstantValueReview;
use derive_helper_removed::DeriveHelperRemoved;
use enum_discriminant_changed::EnumDiscriminantChanged;
use enum_discriminants_undefined::EnumDiscriminantsUndefined;
use enum_exhaustive_added::EnumExhaustiveAdded;
use enum_nonexhaustive_added::EnumNonexhaustiveAdded;
use enum_nonexhaustive_removed::EnumNonexhaustiveRemoved;
use enum_variant_added::EnumVariantAdded;
use enum_variant_field_added::EnumVariantFieldAdded;
use export_name_changed::ExportNameChanged;
use function_abi_changed::FunctionAbiChanged;
use function_declaration_added::FunctionDeclarationAdded;
use function_deprecation_added::FunctionDeprecationAdded;
use function_must_use_added::FunctionMustUseAdded;
use function_unsafe_added::FunctionUnsafeAdded;
use function_unsafe_removed::FunctionUnsafeRemoved;
use generic_parameters_changed::GenericParametersChanged;
use impl_associated_type_changed::ImplAssociatedTypeChanged;
use inherent_method_receiver_changed::InherentMethodReceiverChanged;
use member_type_changed::MemberTypeChanged;
use object_declaration_removed::ObjectDeclarationRemoved;
use object_kind_changed::ObjectKindChanged;
use object_visibility_narrowed::ObjectVisibilityNarrowed;
use parameter_declaration_removed::ParameterDeclarationRemoved;
use parameter_required_added::ParameterRequiredAdded;
use parameter_type_changed::ParameterTypeChanged;
use parameter_type_widened::ParameterTypeWidened;
use reexport_removed::ReexportRemoved;
use repr_integer_changed::ReprIntegerChanged;
use repr_transparent_removed::ReprTransparentRemoved;
use return_type_changed::ReturnTypeChanged;
use struct_exhaustive_added::StructExhaustiveAdded;
use struct_field_added::StructFieldAdded;
use struct_kind_changed::StructKindChanged;
use struct_opaque_added::StructOpaqueAdded;
use target_feature_added::TargetFeatureAdded;
use trait_associated_type_added::TraitAssociatedTypeAdded;
use trait_associated_type_bounds_changed::TraitAssociatedTypeBoundsChanged;
use trait_constant_added::TraitConstantAdded;
use trait_deprecation_added::TraitDeprecationAdded;
use trait_dyn_removed::TraitDynRemoved;
use trait_method_added::TraitMethodAdded;
use trait_method_receiver_changed::TraitMethodReceiverChanged;
use trait_sealed_added::TraitSealedAdded;
use trait_sealed_removed::TraitSealedRemoved;
use trait_supertrait_added::TraitSupertraitAdded;
use trait_supertrait_removed::TraitSupertraitRemoved;
use tuple_struct_field_added::TupleStructFieldAdded;
use type_copy_added::TypeCopyAdded;
use type_deprecation_added::TypeDeprecationAdded;
use type_derive_removed::TypeDeriveRemoved;
use type_lifetime_params_changed::TypeLifetimeParamsChanged;
use union_declaration_added::UnionDeclarationAdded;
use variant_deprecation_added::VariantDeprecationAdded;

/// The Rust breakage rules, in the order cargo-semver-checks lists them: Major first.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ObjectDeclarationRemoved),
        Box::new(TraitSupertraitAdded),
        Box::new(TraitSealedAdded),
        Box::new(TraitDynRemoved),
        Box::new(TraitMethodAdded),
        Box::new(TraitConstantAdded),
        Box::new(ObjectKindChanged),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(TraitSupertraitRemoved),
        Box::new(MemberTypeChanged),
        Box::new(ParameterDeclarationRemoved),
        Box::new(ParameterRequiredAdded),
        Box::new(ParameterTypeChanged),
        Box::new(ParameterTypeWidened),
        Box::new(ReturnTypeChanged),
        Box::new(EnumVariantAdded),
        Box::new(EnumVariantFieldAdded),
        Box::new(EnumDiscriminantsUndefined),
        Box::new(EnumDiscriminantChanged),
        Box::new(EnumNonexhaustiveAdded),
        Box::new(FunctionUnsafeAdded),
        Box::new(FunctionAbiChanged),
        Box::new(TypeDeriveRemoved),
        Box::new(TypeCopyAdded),
        Box::new(StructExhaustiveAdded),
        Box::new(StructFieldAdded),
        Box::new(StructOpaqueAdded),
        Box::new(EnumExhaustiveAdded),
        Box::new(FunctionDeclarationAdded),
        Box::new(FunctionMustUseAdded),
        Box::new(UnionDeclarationAdded),
        Box::new(TypeDeprecationAdded),
        Box::new(TraitDeprecationAdded),
        Box::new(FunctionDeprecationAdded),
        Box::new(VariantDeprecationAdded),
        Box::new(EnumNonexhaustiveRemoved),
        Box::new(FunctionUnsafeRemoved),
        Box::new(TraitSealedRemoved),
        Box::new(ConstantValueReview),
        Box::new(TypeLifetimeParamsChanged),
        Box::new(GenericParametersChanged),
        Box::new(AutoTraitImplRemoved),
        Box::new(DeriveHelperRemoved),
        Box::new(ExportNameChanged),
        Box::new(ReexportRemoved),
        Box::new(ReprIntegerChanged),
        Box::new(ReprTransparentRemoved),
        Box::new(StructKindChanged),
        Box::new(TargetFeatureAdded),
        Box::new(TraitMethodReceiverChanged),
        Box::new(InherentMethodReceiverChanged),
        Box::new(TupleStructFieldAdded),
        Box::new(TraitAssociatedTypeAdded),
        Box::new(TraitAssociatedTypeBoundsChanged),
        Box::new(BlanketImplAdded),
        Box::new(BlanketImplRemoved),
        Box::new(ImplAssociatedTypeChanged),
    ]
}
