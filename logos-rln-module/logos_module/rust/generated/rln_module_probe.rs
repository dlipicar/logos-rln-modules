// rln_module_probe.rs: the Rust side of the rln_module layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of rln_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::rln_module_types as t__;
use ::logos_rust_sdk::logos_sdk as sdk__;

fn w__(o: &mut ::std::string::String, line: ::std::string::String) {
    o.push_str(&line);
    o.push('\n');
}

/// The figures the C probe prints, in its order.
#[rustfmt::skip]
pub fn layout() -> ::std::string::String {
    use ::core::mem::{align_of, offset_of, size_of};
    let mut o__ = ::std::string::String::new();
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_0_1024_t", size_of::<t__::C::logos_tstr_size_0_1024_t>(), align_of::<t__::C::logos_tstr_size_0_1024_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_0_130_t", size_of::<t__::C::logos_tstr_size_0_130_t>(), align_of::<t__::C::logos_tstr_size_0_130_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_0_16384_t", size_of::<t__::C::logos_tstr_size_0_16384_t>(), align_of::<t__::C::logos_tstr_size_0_16384_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_0_2097152_t", size_of::<t__::C::logos_tstr_size_0_2097152_t>(), align_of::<t__::C::logos_tstr_size_0_2097152_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_0_256_t", size_of::<t__::C::logos_tstr_size_0_256_t>(), align_of::<t__::C::logos_tstr_size_0_256_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_0_32_t", size_of::<t__::C::logos_tstr_size_0_32_t>(), align_of::<t__::C::logos_tstr_size_0_32_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_0_4096_t", size_of::<t__::C::logos_tstr_size_0_4096_t>(), align_of::<t__::C::logos_tstr_size_0_4096_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_0_64_t", size_of::<t__::C::logos_tstr_size_0_64_t>(), align_of::<t__::C::logos_tstr_size_0_64_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_1024_t", size_of::<t__::C::logos_tstr_size_1_1024_t>(), align_of::<t__::C::logos_tstr_size_1_1024_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_1048576_t", size_of::<t__::C::logos_tstr_size_1_1048576_t>(), align_of::<t__::C::logos_tstr_size_1_1048576_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_16384_t", size_of::<t__::C::logos_tstr_size_1_16384_t>(), align_of::<t__::C::logos_tstr_size_1_16384_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_262144_t", size_of::<t__::C::logos_tstr_size_1_262144_t>(), align_of::<t__::C::logos_tstr_size_1_262144_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_4096_t", size_of::<t__::C::logos_tstr_size_1_4096_t>(), align_of::<t__::C::logos_tstr_size_1_4096_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_64_t", size_of::<t__::C::logos_tstr_size_1_64_t>(), align_of::<t__::C::logos_tstr_size_1_64_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_65536_t", size_of::<t__::C::logos_tstr_size_1_65536_t>(), align_of::<t__::C::logos_tstr_size_1_65536_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Failure_class_KIND_t", size_of::<t__::C::logos_rln_Failure_class_KIND_t>(), align_of::<t__::C::logos_rln_Failure_class_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_class_CASE_Budget_exhausted", t__::C::LOGOS_ARM_rln_Failure_class_CASE_Budget_exhausted));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_class_CASE_Not_ready", t__::C::LOGOS_ARM_rln_Failure_class_CASE_Not_ready));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_class_CASE_Permanent", t__::C::LOGOS_ARM_rln_Failure_class_CASE_Permanent));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_class_CASE_Transient", t__::C::LOGOS_ARM_rln_Failure_class_CASE_Transient));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Failure_class_t", size_of::<t__::C::logos_rln_Failure_class_t>(), align_of::<t__::C::logos_rln_Failure_class_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Failure_class_t", "kind", offset_of!(t__::C::logos_rln_Failure_class_t, kind), size_of::<t__::C::logos_rln_Failure_class_KIND_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Failure_kind_KIND_t", size_of::<t__::C::logos_rln_Failure_kind_KIND_t>(), align_of::<t__::C::logos_rln_Failure_kind_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Ambiguous_selection", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Ambiguous_selection));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Bad_password", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Bad_password));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Budget_exhausted", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Budget_exhausted));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Internal", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Internal));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Invalid_argument", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Invalid_argument));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Keychain_unavailable", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Keychain_unavailable));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Locked", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Locked));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Malformed_reply", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Malformed_reply));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_No_usable_membership", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_No_usable_membership));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Not_ready", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Not_ready));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Permanent", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Permanent));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Provider_failure", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Provider_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Stopping", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Stopping));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Too_large", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Too_large));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Transient", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Transient));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Unknown_membership", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Unknown_membership));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Failure_kind_CASE_Unknown_registry", t__::C::LOGOS_ARM_rln_Failure_kind_CASE_Unknown_registry));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Failure_kind_t", size_of::<t__::C::logos_rln_Failure_kind_t>(), align_of::<t__::C::logos_rln_Failure_kind_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Failure_kind_t", "kind", offset_of!(t__::C::logos_rln_Failure_kind_t, kind), size_of::<t__::C::logos_rln_Failure_kind_KIND_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Generate_proof_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Generate_proof_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Generate_proof_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Generate_proof_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Generate_proof_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_16384_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_epoch_quota_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_epoch_quota_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Get_epoch_quota_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_4096_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_membership_state_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Get_membership_state_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Get_membership_state_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_membership_state_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Get_membership_state_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_4096_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_memberships_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Get_memberships_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Get_memberships_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_memberships_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Get_memberships_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_1048576_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_merkle_proof_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_merkle_proof_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Get_merkle_proof_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_262144_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_registry_parameters_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_registry_parameters_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Get_registry_parameters_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_4096_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_valid_roots_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_valid_roots_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Get_valid_roots_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_65536_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Lock_keystore_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Lock_keystore_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Lock_keystore_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Lock_keystore_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Lock_keystore_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_4096_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Membership_state_changed_event_t", size_of::<t__::C::logos_rln_Membership_state_changed_event_t>(), align_of::<t__::C::logos_rln_Membership_state_changed_event_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Membership_state_changed_event_t", "membership_hash", offset_of!(t__::C::logos_rln_Membership_state_changed_event_t, membership_hash), size_of::<t__::C::logos_tstr_size_0_130_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Membership_state_changed_event_t", "previous", offset_of!(t__::C::logos_rln_Membership_state_changed_event_t, previous), size_of::<t__::C::logos_tstr_size_0_64_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Membership_state_changed_event_t", "registry_id", offset_of!(t__::C::logos_rln_Membership_state_changed_event_t, registry_id), size_of::<t__::C::logos_tstr_size_0_256_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Membership_state_changed_event_t", "rln_identifier", offset_of!(t__::C::logos_rln_Membership_state_changed_event_t, rln_identifier), size_of::<t__::C::logos_tstr_size_0_130_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Membership_state_changed_event_t", "state", offset_of!(t__::C::logos_rln_Membership_state_changed_event_t, state), size_of::<t__::C::logos_tstr_size_1_64_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Register_membership_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Register_membership_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Register_membership_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Register_membership_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Register_membership_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_16384_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Registry_id_t", size_of::<t__::C::logos_rln_Registry_id_t>(), align_of::<t__::C::logos_rln_Registry_id_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Remember_keystore_password_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Remember_keystore_password_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Remember_keystore_password_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_4096_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Rln_identifier_t", size_of::<t__::C::logos_rln_Rln_identifier_t>(), align_of::<t__::C::logos_rln_Rln_identifier_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Select_membership_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Select_membership_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Select_membership_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Select_membership_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Select_membership_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_16384_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Timestamp_t", size_of::<t__::C::logos_rln_Timestamp_t>(), align_of::<t__::C::logos_rln_Timestamp_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Unlock_keystore_auto_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Unlock_keystore_auto_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_4096_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Unlock_keystore_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Unlock_keystore_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Unlock_keystore_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_4096_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Validate_proof_response_AR_Map_value_t", size_of::<t__::C::logos_rln_Validate_proof_response_AR_Map_value_t>(), align_of::<t__::C::logos_rln_Validate_proof_response_AR_Map_value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Validate_proof_response_AR_Map_value_t", "value", offset_of!(t__::C::logos_rln_Validate_proof_response_AR_Map_value_t, value), size_of::<t__::C::logos_tstr_size_1_16384_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Failure_t", size_of::<t__::C::logos_rln_Failure_t>(), align_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Failure_t", "class_", offset_of!(t__::C::logos_rln_Failure_t, class_), size_of::<t__::C::logos_rln_Failure_class_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Failure_t", "kind", offset_of!(t__::C::logos_rln_Failure_t, kind), size_of::<t__::C::logos_rln_Failure_kind_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Failure_t", "has_message", offset_of!(t__::C::logos_rln_Failure_t, has_message), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Failure_t", "message", offset_of!(t__::C::logos_rln_Failure_t, message), size_of::<t__::C::logos_tstr_size_1_1024_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Generate_proof_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Generate_proof_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Generate_proof_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Generate_proof_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Generate_proof_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_epoch_quota_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_epoch_quota_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Get_epoch_quota_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_membership_state_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Get_membership_state_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Get_membership_state_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_membership_state_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Get_membership_state_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_memberships_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Get_memberships_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Get_memberships_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_memberships_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Get_memberships_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_merkle_proof_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_merkle_proof_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Get_merkle_proof_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_registry_parameters_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_registry_parameters_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Get_registry_parameters_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_valid_roots_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_valid_roots_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Get_valid_roots_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Lock_keystore_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Lock_keystore_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Lock_keystore_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Lock_keystore_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Lock_keystore_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Register_membership_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Register_membership_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Register_membership_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Register_membership_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Register_membership_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Remember_keystore_password_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Remember_keystore_password_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Remember_keystore_password_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Select_membership_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Select_membership_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Select_membership_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Select_membership_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Select_membership_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Unlock_keystore_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Unlock_keystore_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Unlock_keystore_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Validate_proof_response_AR_Map_failure_t", size_of::<t__::C::logos_rln_Validate_proof_response_AR_Map_failure_t>(), align_of::<t__::C::logos_rln_Validate_proof_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Validate_proof_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_rln_Validate_proof_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_rln_Failure_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Generate_proof_response_KIND_t", size_of::<t__::C::logos_rln_Generate_proof_response_KIND_t>(), align_of::<t__::C::logos_rln_Generate_proof_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Generate_proof_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Generate_proof_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Generate_proof_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Generate_proof_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Generate_proof_response_t", size_of::<t__::C::logos_rln_Generate_proof_response_t>(), align_of::<t__::C::logos_rln_Generate_proof_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Generate_proof_response_t", "kind", offset_of!(t__::C::logos_rln_Generate_proof_response_t, kind), size_of::<t__::C::logos_rln_Generate_proof_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Generate_proof_response_t", "value", offset_of!(t__::C::logos_rln_Generate_proof_response_t, value), size_of::<t__::C::logos_rln_Generate_proof_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Generate_proof_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Generate_proof_response_t, value) + offset_of!(t__::C::logos_rln_Generate_proof_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Generate_proof_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Generate_proof_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Generate_proof_response_t, value) + offset_of!(t__::C::logos_rln_Generate_proof_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Generate_proof_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Get_epoch_quota_response_KIND_t", size_of::<t__::C::logos_rln_Get_epoch_quota_response_KIND_t>(), align_of::<t__::C::logos_rln_Get_epoch_quota_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_epoch_quota_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Get_epoch_quota_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_epoch_quota_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Get_epoch_quota_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_epoch_quota_response_t", size_of::<t__::C::logos_rln_Get_epoch_quota_response_t>(), align_of::<t__::C::logos_rln_Get_epoch_quota_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_epoch_quota_response_t", "kind", offset_of!(t__::C::logos_rln_Get_epoch_quota_response_t, kind), size_of::<t__::C::logos_rln_Get_epoch_quota_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_epoch_quota_response_t", "value", offset_of!(t__::C::logos_rln_Get_epoch_quota_response_t, value), size_of::<t__::C::logos_rln_Get_epoch_quota_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_epoch_quota_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Get_epoch_quota_response_t, value) + offset_of!(t__::C::logos_rln_Get_epoch_quota_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_epoch_quota_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Get_epoch_quota_response_t, value) + offset_of!(t__::C::logos_rln_Get_epoch_quota_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Get_membership_state_response_KIND_t", size_of::<t__::C::logos_rln_Get_membership_state_response_KIND_t>(), align_of::<t__::C::logos_rln_Get_membership_state_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_membership_state_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Get_membership_state_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_membership_state_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Get_membership_state_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_membership_state_response_t", size_of::<t__::C::logos_rln_Get_membership_state_response_t>(), align_of::<t__::C::logos_rln_Get_membership_state_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_membership_state_response_t", "kind", offset_of!(t__::C::logos_rln_Get_membership_state_response_t, kind), size_of::<t__::C::logos_rln_Get_membership_state_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_membership_state_response_t", "value", offset_of!(t__::C::logos_rln_Get_membership_state_response_t, value), size_of::<t__::C::logos_rln_Get_membership_state_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_membership_state_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Get_membership_state_response_t, value) + offset_of!(t__::C::logos_rln_Get_membership_state_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Get_membership_state_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_membership_state_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Get_membership_state_response_t, value) + offset_of!(t__::C::logos_rln_Get_membership_state_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Get_membership_state_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Get_memberships_response_KIND_t", size_of::<t__::C::logos_rln_Get_memberships_response_KIND_t>(), align_of::<t__::C::logos_rln_Get_memberships_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_memberships_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Get_memberships_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_memberships_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Get_memberships_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_memberships_response_t", size_of::<t__::C::logos_rln_Get_memberships_response_t>(), align_of::<t__::C::logos_rln_Get_memberships_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_memberships_response_t", "kind", offset_of!(t__::C::logos_rln_Get_memberships_response_t, kind), size_of::<t__::C::logos_rln_Get_memberships_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_memberships_response_t", "value", offset_of!(t__::C::logos_rln_Get_memberships_response_t, value), size_of::<t__::C::logos_rln_Get_memberships_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_memberships_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Get_memberships_response_t, value) + offset_of!(t__::C::logos_rln_Get_memberships_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Get_memberships_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_memberships_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Get_memberships_response_t, value) + offset_of!(t__::C::logos_rln_Get_memberships_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Get_memberships_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Get_merkle_proof_response_KIND_t", size_of::<t__::C::logos_rln_Get_merkle_proof_response_KIND_t>(), align_of::<t__::C::logos_rln_Get_merkle_proof_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_merkle_proof_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Get_merkle_proof_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_merkle_proof_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Get_merkle_proof_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_merkle_proof_response_t", size_of::<t__::C::logos_rln_Get_merkle_proof_response_t>(), align_of::<t__::C::logos_rln_Get_merkle_proof_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_merkle_proof_response_t", "kind", offset_of!(t__::C::logos_rln_Get_merkle_proof_response_t, kind), size_of::<t__::C::logos_rln_Get_merkle_proof_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_merkle_proof_response_t", "value", offset_of!(t__::C::logos_rln_Get_merkle_proof_response_t, value), size_of::<t__::C::logos_rln_Get_merkle_proof_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_merkle_proof_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Get_merkle_proof_response_t, value) + offset_of!(t__::C::logos_rln_Get_merkle_proof_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_merkle_proof_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Get_merkle_proof_response_t, value) + offset_of!(t__::C::logos_rln_Get_merkle_proof_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Get_registry_parameters_response_KIND_t", size_of::<t__::C::logos_rln_Get_registry_parameters_response_KIND_t>(), align_of::<t__::C::logos_rln_Get_registry_parameters_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_registry_parameters_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Get_registry_parameters_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_registry_parameters_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Get_registry_parameters_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_registry_parameters_response_t", size_of::<t__::C::logos_rln_Get_registry_parameters_response_t>(), align_of::<t__::C::logos_rln_Get_registry_parameters_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_registry_parameters_response_t", "kind", offset_of!(t__::C::logos_rln_Get_registry_parameters_response_t, kind), size_of::<t__::C::logos_rln_Get_registry_parameters_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_registry_parameters_response_t", "value", offset_of!(t__::C::logos_rln_Get_registry_parameters_response_t, value), size_of::<t__::C::logos_rln_Get_registry_parameters_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_registry_parameters_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Get_registry_parameters_response_t, value) + offset_of!(t__::C::logos_rln_Get_registry_parameters_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_registry_parameters_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Get_registry_parameters_response_t, value) + offset_of!(t__::C::logos_rln_Get_registry_parameters_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Get_valid_roots_response_KIND_t", size_of::<t__::C::logos_rln_Get_valid_roots_response_KIND_t>(), align_of::<t__::C::logos_rln_Get_valid_roots_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_valid_roots_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Get_valid_roots_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Get_valid_roots_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Get_valid_roots_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Get_valid_roots_response_t", size_of::<t__::C::logos_rln_Get_valid_roots_response_t>(), align_of::<t__::C::logos_rln_Get_valid_roots_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_valid_roots_response_t", "kind", offset_of!(t__::C::logos_rln_Get_valid_roots_response_t, kind), size_of::<t__::C::logos_rln_Get_valid_roots_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Get_valid_roots_response_t", "value", offset_of!(t__::C::logos_rln_Get_valid_roots_response_t, value), size_of::<t__::C::logos_rln_Get_valid_roots_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_valid_roots_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Get_valid_roots_response_t, value) + offset_of!(t__::C::logos_rln_Get_valid_roots_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Get_valid_roots_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Get_valid_roots_response_t, value) + offset_of!(t__::C::logos_rln_Get_valid_roots_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Lock_keystore_response_KIND_t", size_of::<t__::C::logos_rln_Lock_keystore_response_KIND_t>(), align_of::<t__::C::logos_rln_Lock_keystore_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Lock_keystore_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Lock_keystore_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Lock_keystore_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Lock_keystore_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Lock_keystore_response_t", size_of::<t__::C::logos_rln_Lock_keystore_response_t>(), align_of::<t__::C::logos_rln_Lock_keystore_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Lock_keystore_response_t", "kind", offset_of!(t__::C::logos_rln_Lock_keystore_response_t, kind), size_of::<t__::C::logos_rln_Lock_keystore_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Lock_keystore_response_t", "value", offset_of!(t__::C::logos_rln_Lock_keystore_response_t, value), size_of::<t__::C::logos_rln_Lock_keystore_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Lock_keystore_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Lock_keystore_response_t, value) + offset_of!(t__::C::logos_rln_Lock_keystore_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Lock_keystore_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Lock_keystore_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Lock_keystore_response_t, value) + offset_of!(t__::C::logos_rln_Lock_keystore_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Lock_keystore_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Register_membership_response_KIND_t", size_of::<t__::C::logos_rln_Register_membership_response_KIND_t>(), align_of::<t__::C::logos_rln_Register_membership_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Register_membership_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Register_membership_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Register_membership_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Register_membership_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Register_membership_response_t", size_of::<t__::C::logos_rln_Register_membership_response_t>(), align_of::<t__::C::logos_rln_Register_membership_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Register_membership_response_t", "kind", offset_of!(t__::C::logos_rln_Register_membership_response_t, kind), size_of::<t__::C::logos_rln_Register_membership_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Register_membership_response_t", "value", offset_of!(t__::C::logos_rln_Register_membership_response_t, value), size_of::<t__::C::logos_rln_Register_membership_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Register_membership_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Register_membership_response_t, value) + offset_of!(t__::C::logos_rln_Register_membership_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Register_membership_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Register_membership_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Register_membership_response_t, value) + offset_of!(t__::C::logos_rln_Register_membership_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Register_membership_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Remember_keystore_password_response_KIND_t", size_of::<t__::C::logos_rln_Remember_keystore_password_response_KIND_t>(), align_of::<t__::C::logos_rln_Remember_keystore_password_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Remember_keystore_password_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Remember_keystore_password_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Remember_keystore_password_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Remember_keystore_password_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Remember_keystore_password_response_t", size_of::<t__::C::logos_rln_Remember_keystore_password_response_t>(), align_of::<t__::C::logos_rln_Remember_keystore_password_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Remember_keystore_password_response_t", "kind", offset_of!(t__::C::logos_rln_Remember_keystore_password_response_t, kind), size_of::<t__::C::logos_rln_Remember_keystore_password_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Remember_keystore_password_response_t", "value", offset_of!(t__::C::logos_rln_Remember_keystore_password_response_t, value), size_of::<t__::C::logos_rln_Remember_keystore_password_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Remember_keystore_password_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Remember_keystore_password_response_t, value) + offset_of!(t__::C::logos_rln_Remember_keystore_password_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Remember_keystore_password_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Remember_keystore_password_response_t, value) + offset_of!(t__::C::logos_rln_Remember_keystore_password_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Select_membership_response_KIND_t", size_of::<t__::C::logos_rln_Select_membership_response_KIND_t>(), align_of::<t__::C::logos_rln_Select_membership_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Select_membership_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Select_membership_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Select_membership_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Select_membership_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Select_membership_response_t", size_of::<t__::C::logos_rln_Select_membership_response_t>(), align_of::<t__::C::logos_rln_Select_membership_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Select_membership_response_t", "kind", offset_of!(t__::C::logos_rln_Select_membership_response_t, kind), size_of::<t__::C::logos_rln_Select_membership_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Select_membership_response_t", "value", offset_of!(t__::C::logos_rln_Select_membership_response_t, value), size_of::<t__::C::logos_rln_Select_membership_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Select_membership_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Select_membership_response_t, value) + offset_of!(t__::C::logos_rln_Select_membership_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Select_membership_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Select_membership_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Select_membership_response_t, value) + offset_of!(t__::C::logos_rln_Select_membership_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Select_membership_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Unlock_keystore_auto_response_KIND_t", size_of::<t__::C::logos_rln_Unlock_keystore_auto_response_KIND_t>(), align_of::<t__::C::logos_rln_Unlock_keystore_auto_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Unlock_keystore_auto_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Unlock_keystore_auto_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Unlock_keystore_auto_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Unlock_keystore_auto_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Unlock_keystore_auto_response_t", size_of::<t__::C::logos_rln_Unlock_keystore_auto_response_t>(), align_of::<t__::C::logos_rln_Unlock_keystore_auto_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Unlock_keystore_auto_response_t", "kind", offset_of!(t__::C::logos_rln_Unlock_keystore_auto_response_t, kind), size_of::<t__::C::logos_rln_Unlock_keystore_auto_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Unlock_keystore_auto_response_t", "value", offset_of!(t__::C::logos_rln_Unlock_keystore_auto_response_t, value), size_of::<t__::C::logos_rln_Unlock_keystore_auto_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Unlock_keystore_auto_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Unlock_keystore_auto_response_t, value) + offset_of!(t__::C::logos_rln_Unlock_keystore_auto_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Unlock_keystore_auto_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Unlock_keystore_auto_response_t, value) + offset_of!(t__::C::logos_rln_Unlock_keystore_auto_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Unlock_keystore_response_KIND_t", size_of::<t__::C::logos_rln_Unlock_keystore_response_KIND_t>(), align_of::<t__::C::logos_rln_Unlock_keystore_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Unlock_keystore_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Unlock_keystore_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Unlock_keystore_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Unlock_keystore_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Unlock_keystore_response_t", size_of::<t__::C::logos_rln_Unlock_keystore_response_t>(), align_of::<t__::C::logos_rln_Unlock_keystore_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Unlock_keystore_response_t", "kind", offset_of!(t__::C::logos_rln_Unlock_keystore_response_t, kind), size_of::<t__::C::logos_rln_Unlock_keystore_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Unlock_keystore_response_t", "value", offset_of!(t__::C::logos_rln_Unlock_keystore_response_t, value), size_of::<t__::C::logos_rln_Unlock_keystore_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Unlock_keystore_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Unlock_keystore_response_t, value) + offset_of!(t__::C::logos_rln_Unlock_keystore_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Unlock_keystore_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Unlock_keystore_response_t, value) + offset_of!(t__::C::logos_rln_Unlock_keystore_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_rln_Validate_proof_response_KIND_t", size_of::<t__::C::logos_rln_Validate_proof_response_KIND_t>(), align_of::<t__::C::logos_rln_Validate_proof_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Validate_proof_response_CASE_Map_failure", t__::C::LOGOS_ARM_rln_Validate_proof_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_rln_Validate_proof_response_CASE_Map_value", t__::C::LOGOS_ARM_rln_Validate_proof_response_CASE_Map_value));
    w__(&mut o__, format!("struct {} {} {}", "logos_rln_Validate_proof_response_t", size_of::<t__::C::logos_rln_Validate_proof_response_t>(), align_of::<t__::C::logos_rln_Validate_proof_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Validate_proof_response_t", "kind", offset_of!(t__::C::logos_rln_Validate_proof_response_t, kind), size_of::<t__::C::logos_rln_Validate_proof_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_rln_Validate_proof_response_t", "value", offset_of!(t__::C::logos_rln_Validate_proof_response_t, value), size_of::<t__::C::logos_rln_Validate_proof_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Validate_proof_response_t", "arm_Map_failure", offset_of!(t__::C::logos_rln_Validate_proof_response_t, value) + offset_of!(t__::C::logos_rln_Validate_proof_response_t_value, arm_Map_failure), size_of::<t__::C::logos_rln_Validate_proof_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_rln_Validate_proof_response_t", "arm_Map_value", offset_of!(t__::C::logos_rln_Validate_proof_response_t, value) + offset_of!(t__::C::logos_rln_Validate_proof_response_t_value, arm_Map_value), size_of::<t__::C::logos_rln_Validate_proof_response_AR_Map_value_t>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("rln.failure", &t__::rln::S__Failure, sdk__::typed::round_trip::<t__::rln::Failure>),
    ("rln.failure_class", &t__::rln::S__FailureClass, sdk__::typed::round_trip::<t__::rln::FailureClass>),
    ("rln.failure_kind", &t__::rln::S__FailureKind, sdk__::typed::round_trip::<t__::rln::FailureKind>),
    ("rln.generate_proof_request", &t__::rln::S__GenerateProofRequest, sdk__::typed::round_trip::<t__::rln::GenerateProofRequest>),
    ("rln.generate_proof_response", &t__::rln::S__GenerateProofResponse, sdk__::typed::round_trip::<t__::rln::GenerateProofResponse>),
    ("rln.get_epoch_quota_request", &t__::rln::S__GetEpochQuotaRequest, sdk__::typed::round_trip::<t__::rln::GetEpochQuotaRequest>),
    ("rln.get_epoch_quota_response", &t__::rln::S__GetEpochQuotaResponse, sdk__::typed::round_trip::<t__::rln::GetEpochQuotaResponse>),
    ("rln.get_membership_state_request", &t__::rln::S__GetMembershipStateRequest, sdk__::typed::round_trip::<t__::rln::GetMembershipStateRequest>),
    ("rln.get_membership_state_response", &t__::rln::S__GetMembershipStateResponse, sdk__::typed::round_trip::<t__::rln::GetMembershipStateResponse>),
    ("rln.get_memberships_request", &t__::rln::S__GetMembershipsRequest, sdk__::typed::round_trip::<t__::rln::GetMembershipsRequest>),
    ("rln.get_memberships_response", &t__::rln::S__GetMembershipsResponse, sdk__::typed::round_trip::<t__::rln::GetMembershipsResponse>),
    ("rln.get_merkle_proof_request", &t__::rln::S__GetMerkleProofRequest, sdk__::typed::round_trip::<t__::rln::GetMerkleProofRequest>),
    ("rln.get_merkle_proof_response", &t__::rln::S__GetMerkleProofResponse, sdk__::typed::round_trip::<t__::rln::GetMerkleProofResponse>),
    ("rln.get_registry_parameters_request", &t__::rln::S__GetRegistryParametersRequest, sdk__::typed::round_trip::<t__::rln::GetRegistryParametersRequest>),
    ("rln.get_registry_parameters_response", &t__::rln::S__GetRegistryParametersResponse, sdk__::typed::round_trip::<t__::rln::GetRegistryParametersResponse>),
    ("rln.get_valid_roots_request", &t__::rln::S__GetValidRootsRequest, sdk__::typed::round_trip::<t__::rln::GetValidRootsRequest>),
    ("rln.get_valid_roots_response", &t__::rln::S__GetValidRootsResponse, sdk__::typed::round_trip::<t__::rln::GetValidRootsResponse>),
    ("rln.lock_keystore_request", &t__::rln::S__LockKeystoreRequest, sdk__::typed::round_trip::<t__::rln::LockKeystoreRequest>),
    ("rln.lock_keystore_response", &t__::rln::S__LockKeystoreResponse, sdk__::typed::round_trip::<t__::rln::LockKeystoreResponse>),
    ("rln.membership_state_changed_event", &t__::rln::S__MembershipStateChangedEvent, sdk__::typed::round_trip::<t__::rln::MembershipStateChangedEvent>),
    ("rln.register_membership_request", &t__::rln::S__RegisterMembershipRequest, sdk__::typed::round_trip::<t__::rln::RegisterMembershipRequest>),
    ("rln.register_membership_response", &t__::rln::S__RegisterMembershipResponse, sdk__::typed::round_trip::<t__::rln::RegisterMembershipResponse>),
    ("rln.registry_id", &t__::rln::S__RegistryId, sdk__::typed::round_trip::<t__::rln::RegistryId>),
    ("rln.remember_keystore_password_request", &t__::rln::S__RememberKeystorePasswordRequest, sdk__::typed::round_trip::<t__::rln::RememberKeystorePasswordRequest>),
    ("rln.remember_keystore_password_response", &t__::rln::S__RememberKeystorePasswordResponse, sdk__::typed::round_trip::<t__::rln::RememberKeystorePasswordResponse>),
    ("rln.rln_identifier", &t__::rln::S__RlnIdentifier, sdk__::typed::round_trip::<t__::rln::RlnIdentifier>),
    ("rln.select_membership_request", &t__::rln::S__SelectMembershipRequest, sdk__::typed::round_trip::<t__::rln::SelectMembershipRequest>),
    ("rln.select_membership_response", &t__::rln::S__SelectMembershipResponse, sdk__::typed::round_trip::<t__::rln::SelectMembershipResponse>),
    ("rln.timestamp", &t__::rln::S__Timestamp, sdk__::typed::round_trip::<t__::rln::Timestamp>),
    ("rln.unlock_keystore_auto_request", &t__::rln::S__UnlockKeystoreAutoRequest, sdk__::typed::round_trip::<t__::rln::UnlockKeystoreAutoRequest>),
    ("rln.unlock_keystore_auto_response", &t__::rln::S__UnlockKeystoreAutoResponse, sdk__::typed::round_trip::<t__::rln::UnlockKeystoreAutoResponse>),
    ("rln.unlock_keystore_request", &t__::rln::S__UnlockKeystoreRequest, sdk__::typed::round_trip::<t__::rln::UnlockKeystoreRequest>),
    ("rln.unlock_keystore_response", &t__::rln::S__UnlockKeystoreResponse, sdk__::typed::round_trip::<t__::rln::UnlockKeystoreResponse>),
    ("rln.validate_proof_request", &t__::rln::S__ValidateProofRequest, sdk__::typed::round_trip::<t__::rln::ValidateProofRequest>),
    ("rln.validate_proof_response", &t__::rln::S__ValidateProofResponse, sdk__::typed::round_trip::<t__::rln::ValidateProofResponse>),
];
