// rln_module_client.rs: typed consumer client for module rln_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of rln_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::rln_module_types as t__;
use ::logos_rust_sdk::logos_sdk as sdk__;

/// Typed consumer client over a materialized [`sdk__::consumer::Route`].
#[derive(Clone, Debug)]
pub struct Client {
    route: sdk__::consumer::Route,
}

#[rustfmt::skip]
impl Client {
    /// Wraps a materialized route.
    pub fn new(route: sdk__::consumer::Route) -> Self { Self { route } }

    /// Borrows the underlying route handle.
    pub fn route(&self) -> &sdk__::consumer::Route { &self.route }

    /// Blocking call to `generate_proof` (`rln.generate_proof`).
    pub fn generate_proof(&self, request: &t__::rln::GenerateProofRequest) -> ::core::result::Result<t__::rln::GenerateProofResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::GenerateProofRequest, t__::rln::GenerateProofResponse>("generate_proof", request, false, false)
    }

    /// Asynchronous future call to `generate_proof` (`rln.generate_proof`).
    pub fn generate_proof_async(&self, request: &t__::rln::GenerateProofRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::GenerateProofResponse> {
        self.route.call_async_typed::<t__::rln::GenerateProofRequest, t__::rln::GenerateProofResponse>("generate_proof", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `generate_proof` (`rln.generate_proof`).
    pub fn prepare_generate_proof(&self, request: &t__::rln::GenerateProofRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::GenerateProofResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::GenerateProofRequest, t__::rln::GenerateProofResponse>("generate_proof", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_epoch_quota` (`rln.get_epoch_quota`).
    pub fn get_epoch_quota(&self, request: &t__::rln::GetEpochQuotaRequest) -> ::core::result::Result<t__::rln::GetEpochQuotaResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::GetEpochQuotaRequest, t__::rln::GetEpochQuotaResponse>("get_epoch_quota", request, false, false)
    }

    /// Asynchronous future call to `get_epoch_quota` (`rln.get_epoch_quota`).
    pub fn get_epoch_quota_async(&self, request: &t__::rln::GetEpochQuotaRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::GetEpochQuotaResponse> {
        self.route.call_async_typed::<t__::rln::GetEpochQuotaRequest, t__::rln::GetEpochQuotaResponse>("get_epoch_quota", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_epoch_quota` (`rln.get_epoch_quota`).
    pub fn prepare_get_epoch_quota(&self, request: &t__::rln::GetEpochQuotaRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::GetEpochQuotaResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::GetEpochQuotaRequest, t__::rln::GetEpochQuotaResponse>("get_epoch_quota", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_membership_state` (`rln.get_membership_state`).
    pub fn get_membership_state(&self, request: &t__::rln::GetMembershipStateRequest) -> ::core::result::Result<t__::rln::GetMembershipStateResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::GetMembershipStateRequest, t__::rln::GetMembershipStateResponse>("get_membership_state", request, false, false)
    }

    /// Asynchronous future call to `get_membership_state` (`rln.get_membership_state`).
    pub fn get_membership_state_async(&self, request: &t__::rln::GetMembershipStateRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::GetMembershipStateResponse> {
        self.route.call_async_typed::<t__::rln::GetMembershipStateRequest, t__::rln::GetMembershipStateResponse>("get_membership_state", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_membership_state` (`rln.get_membership_state`).
    pub fn prepare_get_membership_state(&self, request: &t__::rln::GetMembershipStateRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::GetMembershipStateResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::GetMembershipStateRequest, t__::rln::GetMembershipStateResponse>("get_membership_state", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_memberships` (`rln.get_memberships`).
    pub fn get_memberships(&self, request: &t__::rln::GetMembershipsRequest) -> ::core::result::Result<t__::rln::GetMembershipsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::GetMembershipsRequest, t__::rln::GetMembershipsResponse>("get_memberships", request, false, false)
    }

    /// Asynchronous future call to `get_memberships` (`rln.get_memberships`).
    pub fn get_memberships_async(&self, request: &t__::rln::GetMembershipsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::GetMembershipsResponse> {
        self.route.call_async_typed::<t__::rln::GetMembershipsRequest, t__::rln::GetMembershipsResponse>("get_memberships", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_memberships` (`rln.get_memberships`).
    pub fn prepare_get_memberships(&self, request: &t__::rln::GetMembershipsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::GetMembershipsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::GetMembershipsRequest, t__::rln::GetMembershipsResponse>("get_memberships", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_merkle_proof` (`rln.get_merkle_proof`).
    pub fn get_merkle_proof(&self, request: &t__::rln::GetMerkleProofRequest) -> ::core::result::Result<t__::rln::GetMerkleProofResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::GetMerkleProofRequest, t__::rln::GetMerkleProofResponse>("get_merkle_proof", request, false, false)
    }

    /// Asynchronous future call to `get_merkle_proof` (`rln.get_merkle_proof`).
    pub fn get_merkle_proof_async(&self, request: &t__::rln::GetMerkleProofRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::GetMerkleProofResponse> {
        self.route.call_async_typed::<t__::rln::GetMerkleProofRequest, t__::rln::GetMerkleProofResponse>("get_merkle_proof", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_merkle_proof` (`rln.get_merkle_proof`).
    pub fn prepare_get_merkle_proof(&self, request: &t__::rln::GetMerkleProofRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::GetMerkleProofResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::GetMerkleProofRequest, t__::rln::GetMerkleProofResponse>("get_merkle_proof", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_registry_parameters` (`rln.get_registry_parameters`).
    pub fn get_registry_parameters(&self, request: &t__::rln::GetRegistryParametersRequest) -> ::core::result::Result<t__::rln::GetRegistryParametersResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::GetRegistryParametersRequest, t__::rln::GetRegistryParametersResponse>("get_registry_parameters", request, false, false)
    }

    /// Asynchronous future call to `get_registry_parameters` (`rln.get_registry_parameters`).
    pub fn get_registry_parameters_async(&self, request: &t__::rln::GetRegistryParametersRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::GetRegistryParametersResponse> {
        self.route.call_async_typed::<t__::rln::GetRegistryParametersRequest, t__::rln::GetRegistryParametersResponse>("get_registry_parameters", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_registry_parameters` (`rln.get_registry_parameters`).
    pub fn prepare_get_registry_parameters(&self, request: &t__::rln::GetRegistryParametersRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::GetRegistryParametersResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::GetRegistryParametersRequest, t__::rln::GetRegistryParametersResponse>("get_registry_parameters", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_valid_roots` (`rln.get_valid_roots`).
    pub fn get_valid_roots(&self, request: &t__::rln::GetValidRootsRequest) -> ::core::result::Result<t__::rln::GetValidRootsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::GetValidRootsRequest, t__::rln::GetValidRootsResponse>("get_valid_roots", request, false, false)
    }

    /// Asynchronous future call to `get_valid_roots` (`rln.get_valid_roots`).
    pub fn get_valid_roots_async(&self, request: &t__::rln::GetValidRootsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::GetValidRootsResponse> {
        self.route.call_async_typed::<t__::rln::GetValidRootsRequest, t__::rln::GetValidRootsResponse>("get_valid_roots", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_valid_roots` (`rln.get_valid_roots`).
    pub fn prepare_get_valid_roots(&self, request: &t__::rln::GetValidRootsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::GetValidRootsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::GetValidRootsRequest, t__::rln::GetValidRootsResponse>("get_valid_roots", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `lock_keystore` (`rln.lock_keystore`).
    pub fn lock_keystore(&self, request: &t__::rln::LockKeystoreRequest) -> ::core::result::Result<t__::rln::LockKeystoreResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::LockKeystoreRequest, t__::rln::LockKeystoreResponse>("lock_keystore", request, false, false)
    }

    /// Asynchronous future call to `lock_keystore` (`rln.lock_keystore`).
    pub fn lock_keystore_async(&self, request: &t__::rln::LockKeystoreRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::LockKeystoreResponse> {
        self.route.call_async_typed::<t__::rln::LockKeystoreRequest, t__::rln::LockKeystoreResponse>("lock_keystore", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `lock_keystore` (`rln.lock_keystore`).
    pub fn prepare_lock_keystore(&self, request: &t__::rln::LockKeystoreRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::LockKeystoreResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::LockKeystoreRequest, t__::rln::LockKeystoreResponse>("lock_keystore", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `register_membership` (`rln.register_membership`).
    pub fn register_membership(&self, request: &t__::rln::RegisterMembershipRequest) -> ::core::result::Result<t__::rln::RegisterMembershipResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::RegisterMembershipRequest, t__::rln::RegisterMembershipResponse>("register_membership", request, false, false)
    }

    /// Asynchronous future call to `register_membership` (`rln.register_membership`).
    pub fn register_membership_async(&self, request: &t__::rln::RegisterMembershipRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::RegisterMembershipResponse> {
        self.route.call_async_typed::<t__::rln::RegisterMembershipRequest, t__::rln::RegisterMembershipResponse>("register_membership", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `register_membership` (`rln.register_membership`).
    pub fn prepare_register_membership(&self, request: &t__::rln::RegisterMembershipRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::RegisterMembershipResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::RegisterMembershipRequest, t__::rln::RegisterMembershipResponse>("register_membership", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `remember_keystore_password` (`rln.remember_keystore_password`).
    pub fn remember_keystore_password(&self, request: &t__::rln::RememberKeystorePasswordRequest) -> ::core::result::Result<t__::rln::RememberKeystorePasswordResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::RememberKeystorePasswordRequest, t__::rln::RememberKeystorePasswordResponse>("remember_keystore_password", request, false, false)
    }

    /// Asynchronous future call to `remember_keystore_password` (`rln.remember_keystore_password`).
    pub fn remember_keystore_password_async(&self, request: &t__::rln::RememberKeystorePasswordRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::RememberKeystorePasswordResponse> {
        self.route.call_async_typed::<t__::rln::RememberKeystorePasswordRequest, t__::rln::RememberKeystorePasswordResponse>("remember_keystore_password", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `remember_keystore_password` (`rln.remember_keystore_password`).
    pub fn prepare_remember_keystore_password(&self, request: &t__::rln::RememberKeystorePasswordRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::RememberKeystorePasswordResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::RememberKeystorePasswordRequest, t__::rln::RememberKeystorePasswordResponse>("remember_keystore_password", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `select_membership` (`rln.select_membership`).
    pub fn select_membership(&self, request: &t__::rln::SelectMembershipRequest) -> ::core::result::Result<t__::rln::SelectMembershipResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::SelectMembershipRequest, t__::rln::SelectMembershipResponse>("select_membership", request, false, false)
    }

    /// Asynchronous future call to `select_membership` (`rln.select_membership`).
    pub fn select_membership_async(&self, request: &t__::rln::SelectMembershipRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::SelectMembershipResponse> {
        self.route.call_async_typed::<t__::rln::SelectMembershipRequest, t__::rln::SelectMembershipResponse>("select_membership", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `select_membership` (`rln.select_membership`).
    pub fn prepare_select_membership(&self, request: &t__::rln::SelectMembershipRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::SelectMembershipResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::SelectMembershipRequest, t__::rln::SelectMembershipResponse>("select_membership", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `unlock_keystore` (`rln.unlock_keystore`).
    pub fn unlock_keystore(&self, request: &sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreRequest>) -> ::core::result::Result<t__::rln::UnlockKeystoreResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::UnlockKeystoreRequest, t__::rln::UnlockKeystoreResponse>("unlock_keystore", request.expose(), true, false)
    }

    /// Asynchronous future call to `unlock_keystore` (`rln.unlock_keystore`).
    pub fn unlock_keystore_async(&self, request: &sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreRequest>, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::UnlockKeystoreResponse> {
        self.route.call_async_typed::<t__::rln::UnlockKeystoreRequest, t__::rln::UnlockKeystoreResponse>("unlock_keystore", request.expose(), timeout_ms, true, false)
    }

    /// Prepares an asynchronous callback call to `unlock_keystore` (`rln.unlock_keystore`).
    pub fn prepare_unlock_keystore(&self, request: &sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreRequest>, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::UnlockKeystoreResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::UnlockKeystoreRequest, t__::rln::UnlockKeystoreResponse>("unlock_keystore", request.expose(), timeout_ms, true, false, on_done)
    }

    /// Blocking call to `unlock_keystore_auto` (`rln.unlock_keystore_auto`).
    pub fn unlock_keystore_auto(&self, request: &t__::rln::UnlockKeystoreAutoRequest) -> ::core::result::Result<sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreAutoResponse>, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::UnlockKeystoreAutoRequest, t__::rln::UnlockKeystoreAutoResponse>("unlock_keystore_auto", request, false, true).map(sdk__::wipe::Sensitive::new)
    }

    /// Asynchronous future call to `unlock_keystore_auto` (`rln.unlock_keystore_auto`).
    pub fn unlock_keystore_auto_async(&self, request: &t__::rln::UnlockKeystoreAutoRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreAutoResponse>> {
        self.route.call_async_sensitive::<t__::rln::UnlockKeystoreAutoRequest, t__::rln::UnlockKeystoreAutoResponse>("unlock_keystore_auto", request, timeout_ms, false)
    }

    /// Prepares an asynchronous callback call to `unlock_keystore_auto` (`rln.unlock_keystore_auto`).
    pub fn prepare_unlock_keystore_auto(&self, request: &t__::rln::UnlockKeystoreAutoRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreAutoResponse>, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::UnlockKeystoreAutoRequest, t__::rln::UnlockKeystoreAutoResponse>("unlock_keystore_auto", request, timeout_ms, false, true, move |r__| on_done(r__.map(sdk__::wipe::Sensitive::new)))
    }

    /// Blocking call to `validate_proof` (`rln.validate_proof`).
    pub fn validate_proof(&self, request: &t__::rln::ValidateProofRequest) -> ::core::result::Result<t__::rln::ValidateProofResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::rln::ValidateProofRequest, t__::rln::ValidateProofResponse>("validate_proof", request, false, false)
    }

    /// Asynchronous future call to `validate_proof` (`rln.validate_proof`).
    pub fn validate_proof_async(&self, request: &t__::rln::ValidateProofRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::rln::ValidateProofResponse> {
        self.route.call_async_typed::<t__::rln::ValidateProofRequest, t__::rln::ValidateProofResponse>("validate_proof", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `validate_proof` (`rln.validate_proof`).
    pub fn prepare_validate_proof(&self, request: &t__::rln::ValidateProofRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::rln::ValidateProofResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::rln::ValidateProofRequest, t__::rln::ValidateProofResponse>("validate_proof", request, timeout_ms, false, false, on_done)
    }

    /// Subscribes to event `rln.membership_state_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_membership_state_changed_event(&self, on_event: impl ::core::ops::Fn(t__::rln::MembershipStateChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::rln::MembershipStateChangedEvent>(on_event, on_end)
    }

}
