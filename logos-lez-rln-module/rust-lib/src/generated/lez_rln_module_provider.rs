// lez_rln_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module lez_rln_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of lez_rln_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::lez_rln_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance with its checked configuration.
    fn init(init: sdk__::provider::ModuleInit, config: t__::configuration::lez_rln::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `check_registry` (`lez_rln.check_registry`).
    fn check_registry(&self, request: t__::lez_rln::CheckRegistryRequest) -> ::core::result::Result<t__::lez_rln::CheckRegistryResponse, sdk__::failure::Failure>;
    /// Handles `get_fee_state` (`lez_rln.get_fee_state`).
    fn get_fee_state(&self, request: t__::lez_rln::GetFeeStateRequest) -> ::core::result::Result<t__::lez_rln::GetFeeStateResponse, sdk__::failure::Failure>;
    /// Handles `get_membership` (`lez_rln.get_membership`).
    fn get_membership(&self, request: t__::lez_rln::GetMembershipRequest) -> ::core::result::Result<t__::lez_rln::GetMembershipResponse, sdk__::failure::Failure>;
    /// Handles `get_merkle_proofs` (`lez_rln.get_merkle_proofs`).
    fn get_merkle_proofs(&self, request: t__::lez_rln::GetMerkleProofsRequest) -> ::core::result::Result<t__::lez_rln::GetMerkleProofsResponse, sdk__::failure::Failure>;
    /// Handles `get_native_balance` (`lez_rln.get_native_balance`).
    fn get_native_balance(&self, request: t__::lez_rln::GetNativeBalanceRequest) -> ::core::result::Result<t__::lez_rln::GetNativeBalanceResponse, sdk__::failure::Failure>;
    /// Handles `get_registry_bounds` (`lez_rln.get_registry_bounds`).
    fn get_registry_bounds(&self, request: t__::lez_rln::GetRegistryBoundsRequest) -> ::core::result::Result<t__::lez_rln::GetRegistryBoundsResponse, sdk__::failure::Failure>;
    /// Handles `get_valid_roots` (`lez_rln.get_valid_roots`).
    fn get_valid_roots(&self, request: t__::lez_rln::GetValidRootsRequest) -> ::core::result::Result<t__::lez_rln::GetValidRootsResponse, sdk__::failure::Failure>;
    /// Handles `register_member` (`lez_rln.register_member`).
    fn register_member(&self, request: t__::lez_rln::RegisterMemberRequest) -> ::core::result::Result<t__::lez_rln::RegisterMemberResponse, sdk__::failure::Failure>;
    /// Handles `use_network` (`lez_rln.use_network`).
    fn use_network(&self, request: t__::lez_rln::UseNetworkRequest) -> ::core::result::Result<t__::lez_rln::UseNetworkResponse, sdk__::failure::Failure>;
    /// Handles `wallet_status` (`lez_rln.wallet_status`).
    fn wallet_status(&self, request: t__::lez_rln::WalletStatusRequest) -> ::core::result::Result<t__::lez_rln::WalletStatusResponse, sdk__::failure::Failure>;
}

/// The confined-mode provider trait for this module (G335, INTERFACE §2.9.2).
/// The module type need not be `Send` or `Sync`: it is created, invoked, destroyed,
/// and dropped exclusively on its confined module thread.
#[rustfmt::skip]
pub trait ConfinedProvider: ::core::marker::Sized + 'static {
    /// Initializes a confined module instance on its module thread with its checked configuration.
    fn init(init: sdk__::async_provider::ConfinedModuleInit, config: t__::configuration::lez_rln::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure>;
    /// Optional teardown hook run on the module thread during destroy step 2 (Fable S6).
    fn destroy(&self) {}
    /// Handles `check_registry` (`lez_rln.check_registry`) asynchronously on the confined module thread.
    fn check_registry(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::CheckRegistryRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::CheckRegistryResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_fee_state` (`lez_rln.get_fee_state`) asynchronously on the confined module thread.
    fn get_fee_state(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::GetFeeStateRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::GetFeeStateResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_membership` (`lez_rln.get_membership`) asynchronously on the confined module thread.
    fn get_membership(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::GetMembershipRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::GetMembershipResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_merkle_proofs` (`lez_rln.get_merkle_proofs`) asynchronously on the confined module thread.
    fn get_merkle_proofs(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::GetMerkleProofsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::GetMerkleProofsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_native_balance` (`lez_rln.get_native_balance`) asynchronously on the confined module thread.
    fn get_native_balance(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::GetNativeBalanceRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::GetNativeBalanceResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_registry_bounds` (`lez_rln.get_registry_bounds`) asynchronously on the confined module thread.
    fn get_registry_bounds(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::GetRegistryBoundsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::GetRegistryBoundsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_valid_roots` (`lez_rln.get_valid_roots`) asynchronously on the confined module thread.
    fn get_valid_roots(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::GetValidRootsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::GetValidRootsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `register_member` (`lez_rln.register_member`) asynchronously on the confined module thread.
    fn register_member(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::RegisterMemberRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::RegisterMemberResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `use_network` (`lez_rln.use_network`) asynchronously on the confined module thread.
    fn use_network(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::UseNetworkRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::UseNetworkResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `wallet_status` (`lez_rln.wallet_status`) asynchronously on the confined module thread.
    fn wallet_status(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lez_rln::WalletStatusRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lez_rln::WalletStatusResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Check_registry_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Check_registry_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Check_registry_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Check_registry_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Failure_code_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Failure_code_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("failed"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("insufficient-balance"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("invalid-commitment"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("invalid-rate-limit"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("registry-full"))),
        5 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("stopping"))),
        6 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("too-large"))),
        7 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("tree-full"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Failure_code_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Failure_code_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Failure_code_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::FailureCode as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        7 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        5 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        6 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 6; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 7; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_fee_state_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_fee_state_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_fee_state_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_fee_state_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_membership_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_membership_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_membership_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_membership_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_merkle_proofs_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_merkle_proofs_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_merkle_proofs_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_merkle_proofs_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_native_balance_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_native_balance_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_native_balance_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_native_balance_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_registry_bounds_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_registry_bounds_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_registry_bounds_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_registry_bounds_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_valid_roots_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_valid_roots_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_valid_roots_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_valid_roots_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Register_member_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Register_member_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Register_member_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Register_member_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Use_network_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Use_network_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Use_network_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Use_network_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Wallet_status_response_AR_Map_value_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Wallet_status_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Wallet_status_response_AR_Map_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Wallet_status_response_AR_Map_value_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_code_t, (&raw const s__.code).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("code"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_detail { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("detail"), unsafe { sdk__::arena::in_text(s__.detail)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_code_t, fv__, (&raw mut d__.code).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("detail") else { d__.has_detail = false; f__.pc = 2; continue; }; d__.has_detail = true; d__.detail = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Check_registry_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Check_registry_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Check_registry_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Check_registry_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_fee_state_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_fee_state_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_fee_state_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_fee_state_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_membership_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_membership_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_membership_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_membership_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_merkle_proofs_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_merkle_proofs_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_merkle_proofs_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_merkle_proofs_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_native_balance_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_native_balance_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_native_balance_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_native_balance_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_registry_bounds_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_registry_bounds_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_registry_bounds_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_registry_bounds_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_valid_roots_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_valid_roots_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_valid_roots_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_valid_roots_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Register_member_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Register_member_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Register_member_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Register_member_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Use_network_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Use_network_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Use_network_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Use_network_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Wallet_status_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Wallet_status_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Wallet_status_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Wallet_status_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Check_registry_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Check_registry_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Check_registry_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Check_registry_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Check_registry_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Check_registry_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Check_registry_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::CheckRegistryResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Check_registry_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Check_registry_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_fee_state_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_fee_state_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_fee_state_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_fee_state_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Get_fee_state_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_fee_state_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_fee_state_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::GetFeeStateResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_fee_state_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_fee_state_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_membership_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_membership_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_membership_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_membership_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Get_membership_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_membership_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_membership_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::GetMembershipResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_membership_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_membership_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_merkle_proofs_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_merkle_proofs_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_merkle_proofs_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_merkle_proofs_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Get_merkle_proofs_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_merkle_proofs_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_merkle_proofs_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::GetMerkleProofsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_merkle_proofs_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_merkle_proofs_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_native_balance_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_native_balance_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_native_balance_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_native_balance_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Get_native_balance_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_native_balance_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_native_balance_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::GetNativeBalanceResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_native_balance_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_native_balance_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_registry_bounds_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_registry_bounds_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_registry_bounds_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_registry_bounds_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Get_registry_bounds_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_registry_bounds_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_registry_bounds_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::GetRegistryBoundsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_registry_bounds_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_registry_bounds_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Get_valid_roots_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Get_valid_roots_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_valid_roots_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Get_valid_roots_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Get_valid_roots_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Get_valid_roots_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Get_valid_roots_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::GetValidRootsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_valid_roots_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_valid_roots_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Register_member_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Register_member_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Register_member_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Register_member_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Register_member_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Register_member_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Register_member_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::RegisterMemberResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Register_member_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Register_member_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Use_network_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Use_network_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Use_network_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Use_network_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Use_network_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Use_network_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Use_network_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::UseNetworkResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Use_network_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Use_network_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lez_rln_Wallet_status_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lez_rln_Wallet_status_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Wallet_status_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lez_rln_Wallet_status_response_AR_Map_value_t, (unsafe { &raw const s__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lez_rln_Wallet_status_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lez_rln_Wallet_status_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lez_rln_Wallet_status_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lez_rln::WalletStatusResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Wallet_status_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Wallet_status_response_AR_Map_value_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

/// Shared-mode runtime bridge for `logos_sdk::provider::SharedHooks<Runtime<M>>`.
#[derive(Debug)]
pub struct Runtime<M>(::core::marker::PhantomData<fn() -> M>);

#[rustfmt::skip]
impl<M: Provider> sdk__::provider::SharedRuntime for Runtime<M> {
    const DECLARES_EVENTS: bool = false;
    const ACCEPTS_ADMISSION_REFERENCE: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    type Instance = M;

    fn create(mut init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::lez_rln::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__)
    }

    fn destroy(instance: M) { M::destroy(instance); }

    fn dispatch(instance: &M, bare: &str, params: &[u8]) -> ::core::result::Result<::std::vec::Vec<u8>, sdk__::failure::Failure> {
        match bare {
            "check_registry" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::CheckRegistryRequest>(params, false)?;
                let resp__ = instance.check_registry(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::CheckRegistryResponse>(&resp__, false)
            }
            "get_fee_state" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetFeeStateRequest>(params, false)?;
                let resp__ = instance.get_fee_state(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::GetFeeStateResponse>(&resp__, false)
            }
            "get_membership" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetMembershipRequest>(params, false)?;
                let resp__ = instance.get_membership(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::GetMembershipResponse>(&resp__, false)
            }
            "get_merkle_proofs" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetMerkleProofsRequest>(params, false)?;
                let resp__ = instance.get_merkle_proofs(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::GetMerkleProofsResponse>(&resp__, false)
            }
            "get_native_balance" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetNativeBalanceRequest>(params, false)?;
                let resp__ = instance.get_native_balance(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::GetNativeBalanceResponse>(&resp__, false)
            }
            "get_registry_bounds" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetRegistryBoundsRequest>(params, false)?;
                let resp__ = instance.get_registry_bounds(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::GetRegistryBoundsResponse>(&resp__, false)
            }
            "get_valid_roots" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetValidRootsRequest>(params, false)?;
                let resp__ = instance.get_valid_roots(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::GetValidRootsResponse>(&resp__, false)
            }
            "register_member" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::RegisterMemberRequest>(params, false)?;
                let resp__ = instance.register_member(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::RegisterMemberResponse>(&resp__, false)
            }
            "use_network" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::UseNetworkRequest>(params, false)?;
                let resp__ = instance.use_network(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::UseNetworkResponse>(&resp__, false)
            }
            "wallet_status" => {
                let req__ = sdk__::provider::decode_request::<t__::lez_rln::WalletStatusRequest>(params, false)?;
                let resp__ = instance.wallet_status(req__)?;
                sdk__::provider::encode_checked_response::<t__::lez_rln::WalletStatusResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_1__: *mut t__::C::logos_lez_rln_Check_registry_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Check_registry_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::CheckRegistryRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.check_registry(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::CheckRegistryResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Check_registry_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Check_registry_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let out_0__: *mut t__::C::logos_lez_rln_Get_fee_state_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_lez_rln_Get_fee_state_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetFeeStateRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_fee_state(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetFeeStateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lez_rln_Get_fee_state_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_fee_state_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_2__: *mut t__::C::logos_lez_rln_Get_membership_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_lez_rln_Get_membership_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.entry("id_commitment_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetMembershipRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_membership(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetMembershipResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_lez_rln_Get_membership_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_membership_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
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
                let out_2__: *mut t__::C::logos_lez_rln_Get_merkle_proofs_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_lez_rln_Get_merkle_proofs_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_2_65536_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_2_65536_t>() }; entries__.entry("leaf_indices_json", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetMerkleProofsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_merkle_proofs(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetMerkleProofsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_lez_rln_Get_merkle_proofs_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_merkle_proofs_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            4 => {
                let out_1__: *mut t__::C::logos_lez_rln_Get_native_balance_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Get_native_balance_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("account_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetNativeBalanceRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_native_balance(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetNativeBalanceResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Get_native_balance_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_native_balance_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            5 => {
                let out_1__: *mut t__::C::logos_lez_rln_Get_registry_bounds_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Get_registry_bounds_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetRegistryBoundsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_registry_bounds(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetRegistryBoundsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Get_registry_bounds_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_registry_bounds_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            6 => {
                let out_1__: *mut t__::C::logos_lez_rln_Get_valid_roots_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Get_valid_roots_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("rln_account_id_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetValidRootsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_valid_roots(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetValidRootsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Get_valid_roots_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_valid_roots_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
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
                let out_4__: *mut t__::C::logos_lez_rln_Register_member_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_lez_rln_Register_member_response_t>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(4);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.entry("id_commitment_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[2].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("payer_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: i64 = unsafe { *params[3].cast::<i64>() }; entries__.entry("rate_limit", sdk__::convert::in_signed(val__));
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::RegisterMemberRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.register_member(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::RegisterMemberResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_lez_rln_Register_member_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Register_member_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_4__ = loc_4__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            8 => {
                let out_1__: *mut t__::C::logos_lez_rln_Use_network_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Use_network_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.entry("reference", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::UseNetworkRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.use_network(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::UseNetworkResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Use_network_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Use_network_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            9 => {
                let out_0__: *mut t__::C::logos_lez_rln_Wallet_status_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_lez_rln_Wallet_status_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::WalletStatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.wallet_status(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::WalletStatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lez_rln_Wallet_status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Wallet_status_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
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
    const HAS_EVENTS: bool = false;
    const ACCEPTS_ADMISSION_REFERENCE: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    const CONFIG_LIVE: bool = false;

    fn init(mut init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::lez_rln::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))
    }

    fn destroy(&self) { self.0.destroy(); }

    fn dispatch_async(self: ::std::rc::Rc<Self>, method: ::std::string::String, params: ::std::vec::Vec<u8>, inv: sdk__::async_provider::Invocation) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<(::std::vec::Vec<u8>, bool), sdk__::failure::Failure>> + 'static>> {
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "check_registry" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::CheckRegistryRequest>(&params, false)?;
                    let resp__ = M::check_registry(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::CheckRegistryResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_fee_state" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetFeeStateRequest>(&params, false)?;
                    let resp__ = M::get_fee_state(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::GetFeeStateResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_membership" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetMembershipRequest>(&params, false)?;
                    let resp__ = M::get_membership(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::GetMembershipResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_merkle_proofs" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetMerkleProofsRequest>(&params, false)?;
                    let resp__ = M::get_merkle_proofs(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::GetMerkleProofsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_native_balance" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetNativeBalanceRequest>(&params, false)?;
                    let resp__ = M::get_native_balance(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::GetNativeBalanceResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_registry_bounds" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetRegistryBoundsRequest>(&params, false)?;
                    let resp__ = M::get_registry_bounds(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::GetRegistryBoundsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_valid_roots" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::GetValidRootsRequest>(&params, false)?;
                    let resp__ = M::get_valid_roots(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::GetValidRootsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "register_member" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::RegisterMemberRequest>(&params, false)?;
                    let resp__ = M::register_member(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::RegisterMemberResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "use_network" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::UseNetworkRequest>(&params, false)?;
                    let resp__ = M::use_network(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::UseNetworkResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "wallet_status" => {
                    let req__ = sdk__::provider::decode_request::<t__::lez_rln::WalletStatusRequest>(&params, false)?;
                    let resp__ = M::wallet_status(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lez_rln::WalletStatusResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_1__: *mut t__::C::logos_lez_rln_Check_registry_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Check_registry_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::CheckRegistryRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::check_registry(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::CheckRegistryResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Check_registry_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Check_registry_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_lez_rln_Check_registry_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let out_0__: *mut t__::C::logos_lez_rln_Get_fee_state_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_lez_rln_Get_fee_state_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetFeeStateRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_fee_state(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetFeeStateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lez_rln_Get_fee_state_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_fee_state_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_lez_rln_Get_fee_state_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_2__: *mut t__::C::logos_lez_rln_Get_membership_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_lez_rln_Get_membership_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.entry("id_commitment_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetMembershipRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_membership(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetMembershipResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_lez_rln_Get_membership_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_membership_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_lez_rln_Get_membership_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            3 => {
                let out_2__: *mut t__::C::logos_lez_rln_Get_merkle_proofs_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_lez_rln_Get_merkle_proofs_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_2_65536_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_2_65536_t>() }; entries__.entry("leaf_indices_json", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetMerkleProofsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_merkle_proofs(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetMerkleProofsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_lez_rln_Get_merkle_proofs_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_merkle_proofs_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_lez_rln_Get_merkle_proofs_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            4 => {
                let out_1__: *mut t__::C::logos_lez_rln_Get_native_balance_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Get_native_balance_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("account_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetNativeBalanceRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_native_balance(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetNativeBalanceResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Get_native_balance_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_native_balance_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_lez_rln_Get_native_balance_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            5 => {
                let out_1__: *mut t__::C::logos_lez_rln_Get_registry_bounds_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Get_registry_bounds_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetRegistryBoundsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_registry_bounds(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetRegistryBoundsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Get_registry_bounds_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_registry_bounds_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_lez_rln_Get_registry_bounds_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            6 => {
                let out_1__: *mut t__::C::logos_lez_rln_Get_valid_roots_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Get_valid_roots_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("rln_account_id_hex", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::GetValidRootsRequest>(&mut req_val__, false) {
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
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::GetValidRootsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Get_valid_roots_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Get_valid_roots_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_lez_rln_Get_valid_roots_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            7 => {
                let out_4__: *mut t__::C::logos_lez_rln_Register_member_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_lez_rln_Register_member_response_t>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(4);
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[0].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("config_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.entry("id_commitment_hex", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_lez_rln_Account_ref_t = unsafe { *params[2].cast::<t__::C::logos_lez_rln_Account_ref_t>() }; entries__.entry("payer_account_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: i64 = unsafe { *params[3].cast::<i64>() }; entries__.entry("rate_limit", sdk__::convert::in_signed(val__));
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::RegisterMemberRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_4_addr__ = out_4__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::register_member(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::RegisterMemberResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_lez_rln_Register_member_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Register_member_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_4_addr__ as *mut t__::C::logos_lez_rln_Register_member_response_t) = loc_4__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            8 => {
                let out_1__: *mut t__::C::logos_lez_rln_Use_network_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lez_rln_Use_network_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.entry("reference", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::UseNetworkRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::use_network(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::UseNetworkResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lez_rln_Use_network_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Use_network_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_lez_rln_Use_network_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            9 => {
                let out_0__: *mut t__::C::logos_lez_rln_Wallet_status_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_lez_rln_Wallet_status_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lez_rln::WalletStatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::wallet_status(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lez_rln::WalletStatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lez_rln_Wallet_status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lez_rln_Wallet_status_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_lez_rln_Wallet_status_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
