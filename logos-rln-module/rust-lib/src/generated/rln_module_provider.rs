// rln_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module rln_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of rln_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::rln_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance with its checked configuration.
    fn init(init: sdk__::provider::ModuleInit, config: t__::configuration::rln::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `generate_proof` (`rln.generate_proof`).
    fn generate_proof(&self, request: t__::rln::GenerateProofRequest) -> ::core::result::Result<t__::rln::GenerateProofResponse, sdk__::failure::Failure>;
    /// Handles `get_epoch_quota` (`rln.get_epoch_quota`).
    fn get_epoch_quota(&self, request: t__::rln::GetEpochQuotaRequest) -> ::core::result::Result<t__::rln::GetEpochQuotaResponse, sdk__::failure::Failure>;
    /// Handles `get_membership_state` (`rln.get_membership_state`).
    fn get_membership_state(&self, request: t__::rln::GetMembershipStateRequest) -> ::core::result::Result<t__::rln::GetMembershipStateResponse, sdk__::failure::Failure>;
    /// Handles `get_memberships` (`rln.get_memberships`).
    fn get_memberships(&self, request: t__::rln::GetMembershipsRequest) -> ::core::result::Result<t__::rln::GetMembershipsResponse, sdk__::failure::Failure>;
    /// Handles `get_merkle_proof` (`rln.get_merkle_proof`).
    fn get_merkle_proof(&self, request: t__::rln::GetMerkleProofRequest) -> ::core::result::Result<t__::rln::GetMerkleProofResponse, sdk__::failure::Failure>;
    /// Handles `get_registry_parameters` (`rln.get_registry_parameters`).
    fn get_registry_parameters(&self, request: t__::rln::GetRegistryParametersRequest) -> ::core::result::Result<t__::rln::GetRegistryParametersResponse, sdk__::failure::Failure>;
    /// Handles `get_valid_roots` (`rln.get_valid_roots`).
    fn get_valid_roots(&self, request: t__::rln::GetValidRootsRequest) -> ::core::result::Result<t__::rln::GetValidRootsResponse, sdk__::failure::Failure>;
    /// Handles `lock_keystore` (`rln.lock_keystore`).
    fn lock_keystore(&self, request: t__::rln::LockKeystoreRequest) -> ::core::result::Result<t__::rln::LockKeystoreResponse, sdk__::failure::Failure>;
    /// Handles `register_membership` (`rln.register_membership`).
    fn register_membership(&self, request: t__::rln::RegisterMembershipRequest) -> ::core::result::Result<t__::rln::RegisterMembershipResponse, sdk__::failure::Failure>;
    /// Handles `remember_keystore_password` (`rln.remember_keystore_password`).
    fn remember_keystore_password(&self, request: t__::rln::RememberKeystorePasswordRequest) -> ::core::result::Result<t__::rln::RememberKeystorePasswordResponse, sdk__::failure::Failure>;
    /// Handles `select_membership` (`rln.select_membership`).
    fn select_membership(&self, request: t__::rln::SelectMembershipRequest) -> ::core::result::Result<t__::rln::SelectMembershipResponse, sdk__::failure::Failure>;
    /// Handles `unlock_keystore` (`rln.unlock_keystore`).
    fn unlock_keystore(&self, request: sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreRequest>) -> ::core::result::Result<t__::rln::UnlockKeystoreResponse, sdk__::failure::Failure>;
    /// Handles `unlock_keystore_auto` (`rln.unlock_keystore_auto`).
    fn unlock_keystore_auto(&self, request: t__::rln::UnlockKeystoreAutoRequest) -> ::core::result::Result<sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreAutoResponse>, sdk__::failure::Failure>;
    /// Handles `validate_proof` (`rln.validate_proof`).
    fn validate_proof(&self, request: t__::rln::ValidateProofRequest) -> ::core::result::Result<t__::rln::ValidateProofResponse, sdk__::failure::Failure>;
}

/// The confined-mode provider trait for this module (G335, INTERFACE §2.9.2).
/// The module type need not be `Send` or `Sync`: it is created, invoked, destroyed,
/// and dropped exclusively on its confined module thread.
#[rustfmt::skip]
pub trait ConfinedProvider: ::core::marker::Sized + 'static {
    /// Initializes a confined module instance on its module thread with its checked configuration.
    fn init(init: sdk__::async_provider::ConfinedModuleInit, config: t__::configuration::rln::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure>;
    /// Optional teardown hook run on the module thread during destroy step 2 (Fable S6).
    fn destroy(&self) {}
    /// Handles `generate_proof` (`rln.generate_proof`) asynchronously on the confined module thread.
    fn generate_proof(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::GenerateProofRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::GenerateProofResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_epoch_quota` (`rln.get_epoch_quota`) asynchronously on the confined module thread.
    fn get_epoch_quota(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::GetEpochQuotaRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::GetEpochQuotaResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_membership_state` (`rln.get_membership_state`) asynchronously on the confined module thread.
    fn get_membership_state(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::GetMembershipStateRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::GetMembershipStateResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_memberships` (`rln.get_memberships`) asynchronously on the confined module thread.
    fn get_memberships(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::GetMembershipsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::GetMembershipsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_merkle_proof` (`rln.get_merkle_proof`) asynchronously on the confined module thread.
    fn get_merkle_proof(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::GetMerkleProofRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::GetMerkleProofResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_registry_parameters` (`rln.get_registry_parameters`) asynchronously on the confined module thread.
    fn get_registry_parameters(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::GetRegistryParametersRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::GetRegistryParametersResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_valid_roots` (`rln.get_valid_roots`) asynchronously on the confined module thread.
    fn get_valid_roots(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::GetValidRootsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::GetValidRootsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `lock_keystore` (`rln.lock_keystore`) asynchronously on the confined module thread.
    fn lock_keystore(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::LockKeystoreRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::LockKeystoreResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `register_membership` (`rln.register_membership`) asynchronously on the confined module thread.
    fn register_membership(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::RegisterMembershipRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::RegisterMembershipResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `remember_keystore_password` (`rln.remember_keystore_password`) asynchronously on the confined module thread.
    fn remember_keystore_password(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::RememberKeystorePasswordRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::RememberKeystorePasswordResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `select_membership` (`rln.select_membership`) asynchronously on the confined module thread.
    fn select_membership(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::SelectMembershipRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::SelectMembershipResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `unlock_keystore` (`rln.unlock_keystore`) asynchronously on the confined module thread.
    fn unlock_keystore(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreRequest>) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::UnlockKeystoreResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `unlock_keystore_auto` (`rln.unlock_keystore_auto`) asynchronously on the confined module thread.
    fn unlock_keystore_auto(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::UnlockKeystoreAutoRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<sdk__::wipe::Sensitive<t__::rln::UnlockKeystoreAutoResponse>, sdk__::failure::Failure>> + 'static>>;
    /// Handles `validate_proof` (`rln.validate_proof`) asynchronously on the confined module thread.
    fn validate_proof(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::rln::ValidateProofRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::rln::ValidateProofResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Failure_class_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Failure_class_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("budget_exhausted"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not_ready"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("permanent"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("transient"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Failure_class_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Failure_class_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Failure_class_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::FailureClass as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        3 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Failure_kind_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Failure_kind_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("ambiguous_selection"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("bad_password"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("budget_exhausted"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("internal"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("invalid_argument"))),
        5 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("keychain_unavailable"))),
        6 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("locked"))),
        7 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("malformed_reply"))),
        8 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("no_usable_membership"))),
        9 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not_ready"))),
        10 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("permanent"))),
        11 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("provider_failure"))),
        12 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("stopping"))),
        13 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("too_large"))),
        14 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("transient"))),
        15 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("unknown_membership"))),
        16 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("unknown_registry"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Failure_kind_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Failure_kind_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Failure_kind_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::FailureKind as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        14 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        7 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        9 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        10 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        15 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 6; ::core::result::Result::Ok(::core::option::Option::None) }
        8 => { d__.kind = 7; ::core::result::Result::Ok(::core::option::Option::None) }
        16 => { d__.kind = 8; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 9; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 10; ::core::result::Result::Ok(::core::option::Option::None) }
        11 => { d__.kind = 11; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 12; ::core::result::Result::Ok(::core::option::Option::None) }
        5 => { d__.kind = 13; ::core::result::Result::Ok(::core::option::Option::None) }
        6 => { d__.kind = 14; ::core::result::Result::Ok(::core::option::Option::None) }
        13 => { d__.kind = 15; ::core::result::Result::Ok(::core::option::Option::None) }
        12 => { d__.kind = 16; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Generate_proof_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Generate_proof_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Generate_proof_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Generate_proof_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_epoch_quota_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_epoch_quota_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_membership_state_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_membership_state_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_membership_state_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_membership_state_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_memberships_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_memberships_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_memberships_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_memberships_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_merkle_proof_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_merkle_proof_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_registry_parameters_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_registry_parameters_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_valid_roots_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_valid_roots_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Lock_keystore_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Lock_keystore_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Lock_keystore_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Lock_keystore_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Membership_state_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Membership_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("membership_hash"), unsafe { sdk__::arena::in_text(s__.membership_hash)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("previous"), unsafe { sdk__::arena::in_text(s__.previous)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("registry_id"), unsafe { sdk__::arena::in_text(s__.registry_id)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("rln_identifier"), unsafe { sdk__::arena::in_text(s__.rln_identifier)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("state"), unsafe { sdk__::arena::in_text(s__.state)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Membership_state_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Membership_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("membership_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.membership_hash = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("previous").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.previous = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("registry_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.registry_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("rln_identifier").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.rln_identifier = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("state").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.state = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Register_membership_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Register_membership_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Register_membership_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Register_membership_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Remember_keystore_password_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Remember_keystore_password_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Select_membership_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Select_membership_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Select_membership_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Select_membership_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Unlock_keystore_auto_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Unlock_keystore_auto_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Unlock_keystore_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Unlock_keystore_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Validate_proof_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Validate_proof_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Validate_proof_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Validate_proof_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_class_t, (&raw const s__.class_).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("class"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_kind_t, (&raw const s__.kind).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("kind"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { if !s__.has_message { f__.pc = 5; continue; } f__.entries.push((sdk__::cbor::Value::text("message"), unsafe { sdk__::arena::in_text(s__.message)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("class").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_class_t, fv__, (&raw mut d__.class_).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_kind_t, fv__, (&raw mut d__.kind).cast(), f__.depth + 1))); }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("message") else { d__.has_message = false; f__.pc = 3; continue; }; d__.has_message = true; d__.message = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Generate_proof_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Generate_proof_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Generate_proof_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Generate_proof_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_epoch_quota_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_epoch_quota_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_epoch_quota_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_membership_state_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_membership_state_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_membership_state_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_membership_state_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_memberships_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_memberships_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_memberships_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_memberships_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_merkle_proof_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_merkle_proof_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_merkle_proof_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_registry_parameters_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_registry_parameters_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_registry_parameters_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_valid_roots_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_valid_roots_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_valid_roots_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Lock_keystore_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Lock_keystore_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Lock_keystore_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Lock_keystore_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Register_membership_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Register_membership_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Register_membership_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Register_membership_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Remember_keystore_password_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Remember_keystore_password_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Remember_keystore_password_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Select_membership_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Select_membership_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Select_membership_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Select_membership_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Unlock_keystore_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Unlock_keystore_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Unlock_keystore_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Validate_proof_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Validate_proof_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Validate_proof_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Validate_proof_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Generate_proof_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Generate_proof_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Generate_proof_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Generate_proof_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Generate_proof_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Generate_proof_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Generate_proof_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::GenerateProofResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Generate_proof_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Generate_proof_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_epoch_quota_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_epoch_quota_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_epoch_quota_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_epoch_quota_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Get_epoch_quota_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_epoch_quota_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_epoch_quota_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::GetEpochQuotaResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_epoch_quota_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_epoch_quota_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_membership_state_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_membership_state_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_membership_state_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_membership_state_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Get_membership_state_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_membership_state_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_membership_state_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::GetMembershipStateResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_membership_state_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_membership_state_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_memberships_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_memberships_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_memberships_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_memberships_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Get_memberships_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_memberships_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_memberships_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::GetMembershipsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_memberships_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_memberships_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_merkle_proof_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_merkle_proof_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_merkle_proof_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_merkle_proof_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Get_merkle_proof_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_merkle_proof_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_merkle_proof_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::GetMerkleProofResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_merkle_proof_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_merkle_proof_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_registry_parameters_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_registry_parameters_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_registry_parameters_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_registry_parameters_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Get_registry_parameters_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_registry_parameters_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_registry_parameters_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::GetRegistryParametersResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_registry_parameters_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_registry_parameters_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Get_valid_roots_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Get_valid_roots_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_valid_roots_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Get_valid_roots_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Get_valid_roots_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Get_valid_roots_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Get_valid_roots_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::GetValidRootsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_valid_roots_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Get_valid_roots_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Lock_keystore_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Lock_keystore_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Lock_keystore_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Lock_keystore_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Lock_keystore_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Lock_keystore_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Lock_keystore_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::LockKeystoreResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Lock_keystore_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Lock_keystore_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Register_membership_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Register_membership_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Register_membership_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Register_membership_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Register_membership_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Register_membership_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Register_membership_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::RegisterMembershipResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Register_membership_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Register_membership_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Remember_keystore_password_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Remember_keystore_password_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Remember_keystore_password_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Remember_keystore_password_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Remember_keystore_password_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Remember_keystore_password_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Remember_keystore_password_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::RememberKeystorePasswordResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Remember_keystore_password_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Remember_keystore_password_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Select_membership_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Select_membership_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Select_membership_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Select_membership_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Select_membership_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Select_membership_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Select_membership_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::SelectMembershipResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Select_membership_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Select_membership_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Unlock_keystore_auto_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Unlock_keystore_auto_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Unlock_keystore_auto_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Unlock_keystore_auto_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Unlock_keystore_auto_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Unlock_keystore_auto_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::UnlockKeystoreAutoResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Unlock_keystore_auto_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Unlock_keystore_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Unlock_keystore_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Unlock_keystore_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Unlock_keystore_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Unlock_keystore_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Unlock_keystore_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Unlock_keystore_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::UnlockKeystoreResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Unlock_keystore_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Unlock_keystore_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_rln_Validate_proof_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_rln_Validate_proof_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Validate_proof_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_rln_Validate_proof_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_rln_Validate_proof_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_rln_Validate_proof_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_rln_Validate_proof_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::rln::ValidateProofResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Validate_proof_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_rln_Validate_proof_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

/// Shared-mode runtime bridge for `logos_sdk::provider::SharedHooks<Runtime<M>>`.
#[derive(Debug)]
pub struct Runtime<M>(::core::marker::PhantomData<fn() -> M>);

#[rustfmt::skip]
impl<M: Provider> sdk__::provider::SharedRuntime for Runtime<M> {
    const DECLARES_EVENTS: bool = true;
    const ACCEPTS_ADMISSION_REFERENCE: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    type Instance = M;

    fn create(mut init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::rln::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__)
    }

    fn destroy(instance: M) { M::destroy(instance); }

    fn dispatch(instance: &M, bare: &str, params: &[u8]) -> ::core::result::Result<::std::vec::Vec<u8>, sdk__::failure::Failure> {
        match bare {
            "generate_proof" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::GenerateProofRequest>(params, false)?;
                let resp__ = instance.generate_proof(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::GenerateProofResponse>(&resp__, false)
            }
            "get_epoch_quota" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::GetEpochQuotaRequest>(params, false)?;
                let resp__ = instance.get_epoch_quota(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::GetEpochQuotaResponse>(&resp__, false)
            }
            "get_membership_state" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::GetMembershipStateRequest>(params, false)?;
                let resp__ = instance.get_membership_state(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::GetMembershipStateResponse>(&resp__, false)
            }
            "get_memberships" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::GetMembershipsRequest>(params, false)?;
                let resp__ = instance.get_memberships(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::GetMembershipsResponse>(&resp__, false)
            }
            "get_merkle_proof" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::GetMerkleProofRequest>(params, false)?;
                let resp__ = instance.get_merkle_proof(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::GetMerkleProofResponse>(&resp__, false)
            }
            "get_registry_parameters" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::GetRegistryParametersRequest>(params, false)?;
                let resp__ = instance.get_registry_parameters(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::GetRegistryParametersResponse>(&resp__, false)
            }
            "get_valid_roots" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::GetValidRootsRequest>(params, false)?;
                let resp__ = instance.get_valid_roots(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::GetValidRootsResponse>(&resp__, false)
            }
            "lock_keystore" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::LockKeystoreRequest>(params, false)?;
                let resp__ = instance.lock_keystore(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::LockKeystoreResponse>(&resp__, false)
            }
            "register_membership" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::RegisterMembershipRequest>(params, false)?;
                let resp__ = instance.register_membership(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::RegisterMembershipResponse>(&resp__, false)
            }
            "remember_keystore_password" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::RememberKeystorePasswordRequest>(params, false)?;
                let resp__ = instance.remember_keystore_password(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::RememberKeystorePasswordResponse>(&resp__, false)
            }
            "select_membership" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::SelectMembershipRequest>(params, false)?;
                let resp__ = instance.select_membership(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::SelectMembershipResponse>(&resp__, false)
            }
            "unlock_keystore" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::UnlockKeystoreRequest>(params, true)?;
                let resp__ = instance.unlock_keystore(sdk__::wipe::Sensitive::new(req__))?;
                sdk__::provider::encode_checked_response::<t__::rln::UnlockKeystoreResponse>(&resp__, false)
            }
            "unlock_keystore_auto" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::UnlockKeystoreAutoRequest>(params, false)?;
                let resp__ = instance.unlock_keystore_auto(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::UnlockKeystoreAutoResponse>(resp__.expose(), true)
            }
            "validate_proof" => {
                let req__ = sdk__::provider::decode_request::<t__::rln::ValidateProofRequest>(params, false)?;
                let resp__ = instance.validate_proof(req__)?;
                sdk__::provider::encode_checked_response::<t__::rln::ValidateProofResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_4__: *mut t__::C::logos_rln_Generate_proof_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_rln_Generate_proof_response_t>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(4);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_2097152_t = unsafe { *params[2].cast::<t__::C::logos_tstr_size_0_2097152_t>() }; entries__.entry("signal_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Timestamp_t = unsafe { *params[3].cast::<t__::C::logos_rln_Timestamp_t>() }; entries__.entry("timestamp", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GenerateProofRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.generate_proof(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GenerateProofResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_rln_Generate_proof_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Generate_proof_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_4__ = loc_4__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let out_3__: *mut t__::C::logos_rln_Get_epoch_quota_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_rln_Get_epoch_quota_response_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(3);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Timestamp_t = unsafe { *params[2].cast::<t__::C::logos_rln_Timestamp_t>() }; entries__.entry("timestamp", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetEpochQuotaRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_epoch_quota(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetEpochQuotaResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_rln_Get_epoch_quota_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_epoch_quota_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_2__: *mut t__::C::logos_rln_Get_membership_state_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_rln_Get_membership_state_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetMembershipStateRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_membership_state(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetMembershipStateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_rln_Get_membership_state_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_membership_state_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            3 => {
                let out_1__: *mut t__::C::logos_rln_Get_memberships_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_rln_Get_memberships_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetMembershipsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_memberships(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetMembershipsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_rln_Get_memberships_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_memberships_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            4 => {
                let out_2__: *mut t__::C::logos_rln_Get_merkle_proof_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_rln_Get_merkle_proof_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: i64 = unsafe { *params[0].cast::<i64>() }; entries__.entry("leaf_index", sdk__::convert::in_signed(val__));
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[1].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetMerkleProofRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_merkle_proof(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetMerkleProofResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_rln_Get_merkle_proof_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_merkle_proof_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            5 => {
                let out_2__: *mut t__::C::logos_rln_Get_registry_parameters_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_rln_Get_registry_parameters_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetRegistryParametersRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_registry_parameters(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetRegistryParametersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_rln_Get_registry_parameters_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_registry_parameters_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            6 => {
                let out_1__: *mut t__::C::logos_rln_Get_valid_roots_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_rln_Get_valid_roots_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetValidRootsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_valid_roots(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetValidRootsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_rln_Get_valid_roots_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_valid_roots_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            7 => {
                let out_0__: *mut t__::C::logos_rln_Lock_keystore_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_rln_Lock_keystore_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::LockKeystoreRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.lock_keystore(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::LockKeystoreResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_rln_Lock_keystore_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Lock_keystore_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            8 => {
                let out_3__: *mut t__::C::logos_rln_Register_membership_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_rln_Register_membership_response_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(3);
                    let val__: t__::C::logos_tstr_size_0_16384_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_16384_t>() }; entries__.entry("options_json", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[1].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[2].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::RegisterMembershipRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.register_membership(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::RegisterMembershipResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_rln_Register_membership_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Register_membership_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            9 => {
                let out_0__: *mut t__::C::logos_rln_Remember_keystore_password_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_rln_Remember_keystore_password_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::RememberKeystorePasswordRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.remember_keystore_password(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::RememberKeystorePasswordResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_rln_Remember_keystore_password_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Remember_keystore_password_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            10 => {
                let out_3__: *mut t__::C::logos_rln_Select_membership_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_rln_Select_membership_response_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(3);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_4096_t = unsafe { *params[2].cast::<t__::C::logos_tstr_size_0_4096_t>() }; entries__.entry("selector_json", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::SelectMembershipRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.select_membership(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::SelectMembershipResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_rln_Select_membership_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Select_membership_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            11 => {
                let out_1__: *mut t__::C::logos_rln_Unlock_keystore_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_rln_Unlock_keystore_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_0_1024_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_1024_t>() }; entries__.entry("password", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::UnlockKeystoreRequest>(&mut req_val__, true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.unlock_keystore(sdk__::wipe::Sensitive::new(req__)) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::UnlockKeystoreResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_rln_Unlock_keystore_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Unlock_keystore_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            12 => {
                let out_0__: *mut t__::C::logos_rln_Unlock_keystore_auto_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_rln_Unlock_keystore_auto_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::UnlockKeystoreAutoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.unlock_keystore_auto(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::UnlockKeystoreAutoResponse>(resp__.expose(), true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_rln_Unlock_keystore_auto_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Unlock_keystore_auto_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if true { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            13 => {
                let out_5__: *mut t__::C::logos_rln_Validate_proof_response_t = unsafe { *params[5].cast::<*mut t__::C::logos_rln_Validate_proof_response_t>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(5);
                    let val__: t__::C::logos_tstr_size_0_16384_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_16384_t>() }; entries__.entry("proof_json", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[1].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[2].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_2097152_t = unsafe { *params[3].cast::<t__::C::logos_tstr_size_0_2097152_t>() }; entries__.entry("signal_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Timestamp_t = unsafe { *params[4].cast::<t__::C::logos_rln_Timestamp_t>() }; entries__.entry("timestamp", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::ValidateProofRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.validate_proof(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::ValidateProofResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_5__: t__::C::logos_rln_Validate_proof_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Validate_proof_response_t, &resp_val__, (&raw mut loc_5__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_5__ = loc_5__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            _ => sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index"),
        }
    }
}

/// Confined-mode runtime bridge for `logos_sdk::async_provider::ConfinedHooks<ConfinedRuntime<M>>`.
pub struct ConfinedRuntime<M>(::std::rc::Rc<M>);

#[rustfmt::skip]
impl<M: ConfinedProvider> sdk__::async_provider::ConfinedRuntime for ConfinedRuntime<M> {
    const HAS_EVENTS: bool = true;
    const ACCEPTS_ADMISSION_REFERENCE: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    const CONFIG_LIVE: bool = false;

    fn init(mut init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::rln::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))
    }

    fn destroy(&self) { self.0.destroy(); }

    fn dispatch_async(self: ::std::rc::Rc<Self>, method: ::std::string::String, params: ::std::vec::Vec<u8>, inv: sdk__::async_provider::Invocation) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<(::std::vec::Vec<u8>, bool), sdk__::failure::Failure>> + 'static>> {
        let params = sdk__::wipe::Sensitive::new(params);
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "generate_proof" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::GenerateProofRequest>(params.expose(), false)?;
                    let resp__ = M::generate_proof(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::GenerateProofResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_epoch_quota" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::GetEpochQuotaRequest>(params.expose(), false)?;
                    let resp__ = M::get_epoch_quota(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::GetEpochQuotaResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_membership_state" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::GetMembershipStateRequest>(params.expose(), false)?;
                    let resp__ = M::get_membership_state(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::GetMembershipStateResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_memberships" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::GetMembershipsRequest>(params.expose(), false)?;
                    let resp__ = M::get_memberships(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::GetMembershipsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_merkle_proof" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::GetMerkleProofRequest>(params.expose(), false)?;
                    let resp__ = M::get_merkle_proof(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::GetMerkleProofResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_registry_parameters" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::GetRegistryParametersRequest>(params.expose(), false)?;
                    let resp__ = M::get_registry_parameters(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::GetRegistryParametersResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_valid_roots" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::GetValidRootsRequest>(params.expose(), false)?;
                    let resp__ = M::get_valid_roots(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::GetValidRootsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "lock_keystore" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::LockKeystoreRequest>(params.expose(), false)?;
                    let resp__ = M::lock_keystore(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::LockKeystoreResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "register_membership" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::RegisterMembershipRequest>(params.expose(), false)?;
                    let resp__ = M::register_membership(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::RegisterMembershipResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "remember_keystore_password" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::RememberKeystorePasswordRequest>(params.expose(), false)?;
                    let resp__ = M::remember_keystore_password(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::RememberKeystorePasswordResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "select_membership" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::SelectMembershipRequest>(params.expose(), false)?;
                    let resp__ = M::select_membership(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::SelectMembershipResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "unlock_keystore" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::UnlockKeystoreRequest>(params.expose(), true)?;
                    let resp__ = M::unlock_keystore(::std::rc::Rc::clone(&self.0), inv, sdk__::wipe::Sensitive::new(req__)).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::UnlockKeystoreResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "unlock_keystore_auto" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::UnlockKeystoreAutoRequest>(params.expose(), false)?;
                    let resp__ = M::unlock_keystore_auto(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::UnlockKeystoreAutoResponse>(resp__.expose(), true)?;
                    ::core::result::Result::Ok((bytes__, true))
                }
                "validate_proof" => {
                    let req__ = sdk__::provider::decode_request::<t__::rln::ValidateProofRequest>(params.expose(), false)?;
                    let resp__ = M::validate_proof(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::rln::ValidateProofResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_4__: *mut t__::C::logos_rln_Generate_proof_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_rln_Generate_proof_response_t>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(4);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_2097152_t = unsafe { *params[2].cast::<t__::C::logos_tstr_size_0_2097152_t>() }; entries__.entry("signal_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Timestamp_t = unsafe { *params[3].cast::<t__::C::logos_rln_Timestamp_t>() }; entries__.entry("timestamp", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GenerateProofRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_4_addr__ = out_4__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::generate_proof(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GenerateProofResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_rln_Generate_proof_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Generate_proof_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_4_addr__ as *mut t__::C::logos_rln_Generate_proof_response_t) = loc_4__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let out_3__: *mut t__::C::logos_rln_Get_epoch_quota_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_rln_Get_epoch_quota_response_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(3);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Timestamp_t = unsafe { *params[2].cast::<t__::C::logos_rln_Timestamp_t>() }; entries__.entry("timestamp", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetEpochQuotaRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_epoch_quota(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetEpochQuotaResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_rln_Get_epoch_quota_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_epoch_quota_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_rln_Get_epoch_quota_response_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_2__: *mut t__::C::logos_rln_Get_membership_state_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_rln_Get_membership_state_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetMembershipStateRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_membership_state(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetMembershipStateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_rln_Get_membership_state_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_membership_state_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_rln_Get_membership_state_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            3 => {
                let out_1__: *mut t__::C::logos_rln_Get_memberships_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_rln_Get_memberships_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetMembershipsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_memberships(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetMembershipsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_rln_Get_memberships_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_memberships_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_rln_Get_memberships_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            4 => {
                let out_2__: *mut t__::C::logos_rln_Get_merkle_proof_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_rln_Get_merkle_proof_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: i64 = unsafe { *params[0].cast::<i64>() }; entries__.entry("leaf_index", sdk__::convert::in_signed(val__));
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[1].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetMerkleProofRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_merkle_proof(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetMerkleProofResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_rln_Get_merkle_proof_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_merkle_proof_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_rln_Get_merkle_proof_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            5 => {
                let out_2__: *mut t__::C::logos_rln_Get_registry_parameters_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_rln_Get_registry_parameters_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetRegistryParametersRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_registry_parameters(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetRegistryParametersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_rln_Get_registry_parameters_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_registry_parameters_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_rln_Get_registry_parameters_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            6 => {
                let out_1__: *mut t__::C::logos_rln_Get_valid_roots_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_rln_Get_valid_roots_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::GetValidRootsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_valid_roots(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::GetValidRootsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_rln_Get_valid_roots_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Get_valid_roots_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_rln_Get_valid_roots_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            7 => {
                let out_0__: *mut t__::C::logos_rln_Lock_keystore_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_rln_Lock_keystore_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::LockKeystoreRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::lock_keystore(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::LockKeystoreResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_rln_Lock_keystore_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Lock_keystore_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_rln_Lock_keystore_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            8 => {
                let out_3__: *mut t__::C::logos_rln_Register_membership_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_rln_Register_membership_response_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(3);
                    let val__: t__::C::logos_tstr_size_0_16384_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_16384_t>() }; entries__.entry("options_json", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[1].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[2].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::RegisterMembershipRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::register_membership(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::RegisterMembershipResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_rln_Register_membership_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Register_membership_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_rln_Register_membership_response_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            9 => {
                let out_0__: *mut t__::C::logos_rln_Remember_keystore_password_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_rln_Remember_keystore_password_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::RememberKeystorePasswordRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::remember_keystore_password(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::RememberKeystorePasswordResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_rln_Remember_keystore_password_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Remember_keystore_password_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_rln_Remember_keystore_password_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            10 => {
                let out_3__: *mut t__::C::logos_rln_Select_membership_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_rln_Select_membership_response_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(3);
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[0].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[1].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_4096_t = unsafe { *params[2].cast::<t__::C::logos_tstr_size_0_4096_t>() }; entries__.entry("selector_json", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::SelectMembershipRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::select_membership(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::SelectMembershipResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_rln_Select_membership_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Select_membership_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_rln_Select_membership_response_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            11 => {
                let out_1__: *mut t__::C::logos_rln_Unlock_keystore_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_rln_Unlock_keystore_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_0_1024_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_1024_t>() }; entries__.entry("password", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::UnlockKeystoreRequest>(&mut req_val__, true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let req__ = sdk__::wipe::Sensitive::new(req__);
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::unlock_keystore(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::UnlockKeystoreResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_rln_Unlock_keystore_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Unlock_keystore_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_rln_Unlock_keystore_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            12 => {
                let out_0__: *mut t__::C::logos_rln_Unlock_keystore_auto_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_rln_Unlock_keystore_auto_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::UnlockKeystoreAutoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::unlock_keystore_auto(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::UnlockKeystoreAutoResponse>(resp__.expose(), true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_rln_Unlock_keystore_auto_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Unlock_keystore_auto_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if true { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_rln_Unlock_keystore_auto_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            13 => {
                let out_5__: *mut t__::C::logos_rln_Validate_proof_response_t = unsafe { *params[5].cast::<*mut t__::C::logos_rln_Validate_proof_response_t>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(5);
                    let val__: t__::C::logos_tstr_size_0_16384_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_16384_t>() }; entries__.entry("proof_json", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Registry_id_t = unsafe { *params[1].cast::<t__::C::logos_rln_Registry_id_t>() }; entries__.entry("registry_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Rln_identifier_t = unsafe { *params[2].cast::<t__::C::logos_rln_Rln_identifier_t>() }; entries__.entry("rln_identifier_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_2097152_t = unsafe { *params[3].cast::<t__::C::logos_tstr_size_0_2097152_t>() }; entries__.entry("signal_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_rln_Timestamp_t = unsafe { *params[4].cast::<t__::C::logos_rln_Timestamp_t>() }; entries__.entry("timestamp", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::rln::ValidateProofRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_5_addr__ = out_5__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::validate_proof(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::rln::ValidateProofResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_5__: t__::C::logos_rln_Validate_proof_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_rln_Validate_proof_response_t, &resp_val__, (&raw mut loc_5__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_5_addr__ as *mut t__::C::logos_rln_Validate_proof_response_t) = loc_5__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
