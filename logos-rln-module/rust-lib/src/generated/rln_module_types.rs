// rln_module_types.rs: the Rust types, codec and schema of the rln_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "513c8faaeac02b35eb091ba41b5ee12f9cb6262e", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0x10, 0x58, 0xe9, 0xbc, 0x16, 0x4d, 0xcc, 0xb4, 0xad, 0xa7, 0x98, 0xbe, 0xd8, 0x93, 0xd9, 0xf7, 0xf0, 0xdb, 0x70, 0xed, 0x4c, 0x76, 0xfb, 0xa6, 0x09, 0xb9, 0x55, 0x89, 0xa7, 0x2f, 0x0d, 0x8f], c_mapping_revision: 7 };

/// The primary contract's schema root (COMMITMENT §9.1).
#[rustfmt::skip]
pub const PRIMARY_ROOT: [u8; 32] = [0xc0, 0x42, 0x59, 0x62, 0xee, 0x43, 0x70, 0xb0, 0x05, 0x26, 0xbb, 0xdc, 0x8f, 0x71, 0x6f, 0xd0, 0x01, 0x37, 0x4a, 0xb6, 0x12, 0xf3, 0x00, 0x3b, 0xf9, 0xeb, 0xe5, 0xed, 0x6f, 0x38, 0xdb, 0x75];

/// The module rln_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_rln_module_MODULE_name"), ("init", "logos_rln_module_MODULE_init"), ("destroy", "logos_rln_module_MODULE_destroy"), ("call_surface", "logos_rln_module_MODULE_call_surface"), ("free", "logos_rln_module_MODULE_free"), ("dispatch", "logos_rln_module_MODULE_dispatch"), ("call", "logos_rln_module_CALL_rln_Generate_proof"), ("call", "logos_rln_module_CALL_rln_Get_epoch_quota"), ("call", "logos_rln_module_CALL_rln_Get_membership_state"), ("call", "logos_rln_module_CALL_rln_Get_memberships"), ("call", "logos_rln_module_CALL_rln_Get_merkle_proof"), ("call", "logos_rln_module_CALL_rln_Get_registry_parameters"), ("call", "logos_rln_module_CALL_rln_Get_valid_roots"), ("call", "logos_rln_module_CALL_rln_Lock_keystore"), ("call", "logos_rln_module_CALL_rln_Register_membership"), ("call", "logos_rln_module_CALL_rln_Remember_keystore_password"), ("call", "logos_rln_module_CALL_rln_Select_membership"), ("call", "logos_rln_module_CALL_rln_Unlock_keystore"), ("call", "logos_rln_module_CALL_rln_Unlock_keystore_auto"), ("call", "logos_rln_module_CALL_rln_Validate_proof")];

#[rustfmt::skip]
pub mod rln {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub class: FailureClass,
    pub kind: FailureKind,
    pub message: ::core::option::Option<sdk__::typed::BoundedText<1, 1024>>,
}
impl sdk__::typed::Encode for Failure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.message.is_some())); sdk__::cbor::write_text(s__, "kind"); sdk__::typed::Encode::encode(&self.kind, s__); sdk__::cbor::write_text(s__, "class"); sdk__::typed::Encode::encode(&self.class, s__); if let ::core::option::Option::Some(x1__) = &self.message { sdk__::cbor::write_text(s__, "message"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for Failure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { class: <FailureClass as sdk__::typed::FromValid>::from_valid(v__.get("class")?)?, kind: <FailureKind as sdk__::typed::FromValid>::from_valid(v__.get("kind")?)?, message: match v__.get("message") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 1024>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Failure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.class); sdk__::wipe::Wipe::wipe(&mut self.kind); if let ::core::option::Option::Some(x1__) = &mut self.message { sdk__::wipe::Wipe::wipe(x1__); } self.message = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Failure { fn schema() -> &'static sdk__::schema::Node { &S__Failure } }
pub static S__Failure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailureClass {
    NotReady,
    Permanent,
    Transient,
    BudgetExhausted,
}
impl sdk__::typed::Encode for FailureClass { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotReady => { sdk__::cbor::write_text(s__, "not_ready"); } Self::Permanent => { sdk__::cbor::write_text(s__, "permanent"); } Self::Transient => { sdk__::cbor::write_text(s__, "transient"); } Self::BudgetExhausted => { sdk__::cbor::write_text(s__, "budget_exhausted"); } } } }
impl sdk__::typed::FromValid for FailureClass { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__FailureClass, v__)? { 0 => ::core::option::Option::Some(Self::NotReady), 1 => ::core::option::Option::Some(Self::Permanent), 2 => ::core::option::Option::Some(Self::Transient), 3 => ::core::option::Option::Some(Self::BudgetExhausted), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for FailureClass { fn wipe(&mut self) { match self { Self::NotReady => {} Self::Permanent => {} Self::Transient => {} Self::BudgetExhausted => {} }} }
impl sdk__::typed::Typed for FailureClass { fn schema() -> &'static sdk__::schema::Node { &S__FailureClass } }
pub static S__FailureClass: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__7, &P__13);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailureKind {
    Locked,
    Internal,
    Stopping,
    NotReady,
    Permanent,
    TooLarge,
    Transient,
    BadPassword,
    MalformedReply,
    BudgetExhausted,
    InvalidArgument,
    ProviderFailure,
    UnknownRegistry,
    UnknownMembership,
    AmbiguousSelection,
    KeychainUnavailable,
    NoUsableMembership,
}
impl sdk__::typed::Encode for FailureKind { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Locked => { sdk__::cbor::write_text(s__, "locked"); } Self::Internal => { sdk__::cbor::write_text(s__, "internal"); } Self::Stopping => { sdk__::cbor::write_text(s__, "stopping"); } Self::NotReady => { sdk__::cbor::write_text(s__, "not_ready"); } Self::Permanent => { sdk__::cbor::write_text(s__, "permanent"); } Self::TooLarge => { sdk__::cbor::write_text(s__, "too_large"); } Self::Transient => { sdk__::cbor::write_text(s__, "transient"); } Self::BadPassword => { sdk__::cbor::write_text(s__, "bad_password"); } Self::MalformedReply => { sdk__::cbor::write_text(s__, "malformed_reply"); } Self::BudgetExhausted => { sdk__::cbor::write_text(s__, "budget_exhausted"); } Self::InvalidArgument => { sdk__::cbor::write_text(s__, "invalid_argument"); } Self::ProviderFailure => { sdk__::cbor::write_text(s__, "provider_failure"); } Self::UnknownRegistry => { sdk__::cbor::write_text(s__, "unknown_registry"); } Self::UnknownMembership => { sdk__::cbor::write_text(s__, "unknown_membership"); } Self::AmbiguousSelection => { sdk__::cbor::write_text(s__, "ambiguous_selection"); } Self::KeychainUnavailable => { sdk__::cbor::write_text(s__, "keychain_unavailable"); } Self::NoUsableMembership => { sdk__::cbor::write_text(s__, "no_usable_membership"); } } } }
impl sdk__::typed::FromValid for FailureKind { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__FailureKind, v__)? { 0 => ::core::option::Option::Some(Self::Locked), 1 => ::core::option::Option::Some(Self::Internal), 2 => ::core::option::Option::Some(Self::Stopping), 3 => ::core::option::Option::Some(Self::NotReady), 4 => ::core::option::Option::Some(Self::Permanent), 5 => ::core::option::Option::Some(Self::TooLarge), 6 => ::core::option::Option::Some(Self::Transient), 7 => ::core::option::Option::Some(Self::BadPassword), 8 => ::core::option::Option::Some(Self::MalformedReply), 9 => ::core::option::Option::Some(Self::BudgetExhausted), 10 => ::core::option::Option::Some(Self::InvalidArgument), 11 => ::core::option::Option::Some(Self::ProviderFailure), 12 => ::core::option::Option::Some(Self::UnknownRegistry), 13 => ::core::option::Option::Some(Self::UnknownMembership), 14 => ::core::option::Option::Some(Self::AmbiguousSelection), 15 => ::core::option::Option::Some(Self::KeychainUnavailable), 16 => ::core::option::Option::Some(Self::NoUsableMembership), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for FailureKind { fn wipe(&mut self) { match self { Self::Locked => {} Self::Internal => {} Self::Stopping => {} Self::NotReady => {} Self::Permanent => {} Self::TooLarge => {} Self::Transient => {} Self::BadPassword => {} Self::MalformedReply => {} Self::BudgetExhausted => {} Self::InvalidArgument => {} Self::ProviderFailure => {} Self::UnknownRegistry => {} Self::UnknownMembership => {} Self::AmbiguousSelection => {} Self::KeychainUnavailable => {} Self::NoUsableMembership => {} }} }
impl sdk__::typed::Typed for FailureKind { fn schema() -> &'static sdk__::schema::Node { &S__FailureKind } }
pub static S__FailureKind: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__31, &P__50);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerateProofRequest {
    pub registry_id: RegistryId,
    pub rln_identifier_hex: RlnIdentifier,
    pub signal_hex: sdk__::typed::BoundedText<0, 2097152>,
    pub timestamp: Timestamp,
}
impl sdk__::typed::Encode for GenerateProofRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "timestamp"); sdk__::typed::Encode::encode(&self.timestamp, s__); sdk__::cbor::write_text(s__, "signal_hex"); sdk__::cbor::write_text(s__, (&self.signal_hex).as_str()); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__); sdk__::cbor::write_text(s__, "rln_identifier_hex"); sdk__::typed::Encode::encode(&self.rln_identifier_hex, s__);  } }
impl sdk__::typed::FromValid for GenerateProofRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, rln_identifier_hex: <RlnIdentifier as sdk__::typed::FromValid>::from_valid(v__.get("rln_identifier_hex")?)?, signal_hex: <sdk__::typed::BoundedText<0, 2097152>>::new((v__.get("signal_hex")?).as_str()?).ok()?, timestamp: <Timestamp as sdk__::typed::FromValid>::from_valid(v__.get("timestamp")?)?, }) } }
impl sdk__::wipe::Wipe for GenerateProofRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.registry_id); sdk__::wipe::Wipe::wipe(&mut self.rln_identifier_hex); sdk__::wipe::Wipe::wipe(&mut self.signal_hex); sdk__::wipe::Wipe::wipe(&mut self.timestamp); } }
impl sdk__::typed::Typed for GenerateProofRequest { fn schema() -> &'static sdk__::schema::Node { &S__GenerateProofRequest } }
pub static S__GenerateProofRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__52);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenerateProofResponse {
    MapValue(GenerateProofResponse_MapValue),
    MapFailure(GenerateProofResponse_MapFailure),
}
impl sdk__::typed::Encode for GenerateProofResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GenerateProofResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GenerateProofResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GenerateProofResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GenerateProofResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GenerateProofResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GenerateProofResponse { fn schema() -> &'static sdk__::schema::Node { &S__GenerateProofResponse } }
pub static S__GenerateProofResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__53, &P__57);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerateProofResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 16384>,
}
impl sdk__::typed::Encode for GenerateProofResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GenerateProofResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 16384>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GenerateProofResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GenerateProofResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GenerateProofResponse_MapValue } }
static S__GenerateProofResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__59);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerateProofResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GenerateProofResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GenerateProofResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GenerateProofResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GenerateProofResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GenerateProofResponse_MapFailure } }
static S__GenerateProofResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__60);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetEpochQuotaRequest {
    pub registry_id: RegistryId,
    pub rln_identifier_hex: RlnIdentifier,
    pub timestamp: Timestamp,
}
impl sdk__::typed::Encode for GetEpochQuotaRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "timestamp"); sdk__::typed::Encode::encode(&self.timestamp, s__); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__); sdk__::cbor::write_text(s__, "rln_identifier_hex"); sdk__::typed::Encode::encode(&self.rln_identifier_hex, s__);  } }
impl sdk__::typed::FromValid for GetEpochQuotaRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, rln_identifier_hex: <RlnIdentifier as sdk__::typed::FromValid>::from_valid(v__.get("rln_identifier_hex")?)?, timestamp: <Timestamp as sdk__::typed::FromValid>::from_valid(v__.get("timestamp")?)?, }) } }
impl sdk__::wipe::Wipe for GetEpochQuotaRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.registry_id); sdk__::wipe::Wipe::wipe(&mut self.rln_identifier_hex); sdk__::wipe::Wipe::wipe(&mut self.timestamp); } }
impl sdk__::typed::Typed for GetEpochQuotaRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetEpochQuotaRequest } }
pub static S__GetEpochQuotaRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__61);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetEpochQuotaResponse {
    MapValue(GetEpochQuotaResponse_MapValue),
    MapFailure(GetEpochQuotaResponse_MapFailure),
}
impl sdk__::typed::Encode for GetEpochQuotaResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetEpochQuotaResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetEpochQuotaResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetEpochQuotaResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetEpochQuotaResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetEpochQuotaResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetEpochQuotaResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetEpochQuotaResponse } }
pub static S__GetEpochQuotaResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__62, &P__66);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetEpochQuotaResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for GetEpochQuotaResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetEpochQuotaResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetEpochQuotaResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetEpochQuotaResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetEpochQuotaResponse_MapValue } }
static S__GetEpochQuotaResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__68);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetEpochQuotaResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetEpochQuotaResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetEpochQuotaResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetEpochQuotaResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetEpochQuotaResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetEpochQuotaResponse_MapFailure } }
static S__GetEpochQuotaResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__69);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMembershipStateRequest {
    pub registry_id: RegistryId,
    pub rln_identifier_hex: RlnIdentifier,
}
impl sdk__::typed::Encode for GetMembershipStateRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__); sdk__::cbor::write_text(s__, "rln_identifier_hex"); sdk__::typed::Encode::encode(&self.rln_identifier_hex, s__);  } }
impl sdk__::typed::FromValid for GetMembershipStateRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, rln_identifier_hex: <RlnIdentifier as sdk__::typed::FromValid>::from_valid(v__.get("rln_identifier_hex")?)?, }) } }
impl sdk__::wipe::Wipe for GetMembershipStateRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.registry_id); sdk__::wipe::Wipe::wipe(&mut self.rln_identifier_hex); } }
impl sdk__::typed::Typed for GetMembershipStateRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipStateRequest } }
pub static S__GetMembershipStateRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__70);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetMembershipStateResponse {
    MapValue(GetMembershipStateResponse_MapValue),
    MapFailure(GetMembershipStateResponse_MapFailure),
}
impl sdk__::typed::Encode for GetMembershipStateResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetMembershipStateResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetMembershipStateResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetMembershipStateResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetMembershipStateResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetMembershipStateResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetMembershipStateResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipStateResponse } }
pub static S__GetMembershipStateResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__71, &P__75);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMembershipStateResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for GetMembershipStateResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetMembershipStateResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetMembershipStateResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetMembershipStateResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipStateResponse_MapValue } }
static S__GetMembershipStateResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__77);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMembershipStateResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetMembershipStateResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetMembershipStateResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetMembershipStateResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetMembershipStateResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipStateResponse_MapFailure } }
static S__GetMembershipStateResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__78);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMembershipsRequest {
    pub registry_id: RegistryId,
}
impl sdk__::typed::Encode for GetMembershipsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__);  } }
impl sdk__::typed::FromValid for GetMembershipsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, }) } }
impl sdk__::wipe::Wipe for GetMembershipsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.registry_id); } }
impl sdk__::typed::Typed for GetMembershipsRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipsRequest } }
pub static S__GetMembershipsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__79);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetMembershipsResponse {
    MapValue(GetMembershipsResponse_MapValue),
    MapFailure(GetMembershipsResponse_MapFailure),
}
impl sdk__::typed::Encode for GetMembershipsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetMembershipsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetMembershipsResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetMembershipsResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetMembershipsResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetMembershipsResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetMembershipsResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipsResponse } }
pub static S__GetMembershipsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__80, &P__84);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMembershipsResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 1048576>,
}
impl sdk__::typed::Encode for GetMembershipsResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetMembershipsResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 1048576>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetMembershipsResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetMembershipsResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipsResponse_MapValue } }
static S__GetMembershipsResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__86);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMembershipsResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetMembershipsResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetMembershipsResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetMembershipsResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetMembershipsResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipsResponse_MapFailure } }
static S__GetMembershipsResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__87);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMerkleProofRequest {
    pub leaf_index: i64,
    pub registry_id: RegistryId,
}
impl sdk__::typed::Encode for GetMerkleProofRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "leaf_index"); sdk__::cbor::write_int(s__, *(&self.leaf_index)); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__);  } }
impl sdk__::typed::FromValid for GetMerkleProofRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { leaf_index: (v__.get("leaf_index")?).as_i64()?, registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, }) } }
impl sdk__::wipe::Wipe for GetMerkleProofRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.leaf_index); sdk__::wipe::Wipe::wipe(&mut self.registry_id); } }
impl sdk__::typed::Typed for GetMerkleProofRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetMerkleProofRequest } }
pub static S__GetMerkleProofRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__88);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetMerkleProofResponse {
    MapValue(GetMerkleProofResponse_MapValue),
    MapFailure(GetMerkleProofResponse_MapFailure),
}
impl sdk__::typed::Encode for GetMerkleProofResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetMerkleProofResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetMerkleProofResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetMerkleProofResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetMerkleProofResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetMerkleProofResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetMerkleProofResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetMerkleProofResponse } }
pub static S__GetMerkleProofResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__89, &P__93);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMerkleProofResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 262144>,
}
impl sdk__::typed::Encode for GetMerkleProofResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetMerkleProofResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 262144>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetMerkleProofResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetMerkleProofResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetMerkleProofResponse_MapValue } }
static S__GetMerkleProofResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__95);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMerkleProofResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetMerkleProofResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetMerkleProofResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetMerkleProofResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetMerkleProofResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetMerkleProofResponse_MapFailure } }
static S__GetMerkleProofResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__96);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetRegistryParametersRequest {
    pub registry_id: RegistryId,
    pub rln_identifier_hex: RlnIdentifier,
}
impl sdk__::typed::Encode for GetRegistryParametersRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__); sdk__::cbor::write_text(s__, "rln_identifier_hex"); sdk__::typed::Encode::encode(&self.rln_identifier_hex, s__);  } }
impl sdk__::typed::FromValid for GetRegistryParametersRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, rln_identifier_hex: <RlnIdentifier as sdk__::typed::FromValid>::from_valid(v__.get("rln_identifier_hex")?)?, }) } }
impl sdk__::wipe::Wipe for GetRegistryParametersRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.registry_id); sdk__::wipe::Wipe::wipe(&mut self.rln_identifier_hex); } }
impl sdk__::typed::Typed for GetRegistryParametersRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetRegistryParametersRequest } }
pub static S__GetRegistryParametersRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__97);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetRegistryParametersResponse {
    MapValue(GetRegistryParametersResponse_MapValue),
    MapFailure(GetRegistryParametersResponse_MapFailure),
}
impl sdk__::typed::Encode for GetRegistryParametersResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetRegistryParametersResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetRegistryParametersResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetRegistryParametersResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetRegistryParametersResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetRegistryParametersResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetRegistryParametersResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetRegistryParametersResponse } }
pub static S__GetRegistryParametersResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__98, &P__102);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetRegistryParametersResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for GetRegistryParametersResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetRegistryParametersResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetRegistryParametersResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetRegistryParametersResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetRegistryParametersResponse_MapValue } }
static S__GetRegistryParametersResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__104);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetRegistryParametersResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetRegistryParametersResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetRegistryParametersResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetRegistryParametersResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetRegistryParametersResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetRegistryParametersResponse_MapFailure } }
static S__GetRegistryParametersResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__105);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetValidRootsRequest {
    pub registry_id: RegistryId,
}
impl sdk__::typed::Encode for GetValidRootsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__);  } }
impl sdk__::typed::FromValid for GetValidRootsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, }) } }
impl sdk__::wipe::Wipe for GetValidRootsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.registry_id); } }
impl sdk__::typed::Typed for GetValidRootsRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetValidRootsRequest } }
pub static S__GetValidRootsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__106);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetValidRootsResponse {
    MapValue(GetValidRootsResponse_MapValue),
    MapFailure(GetValidRootsResponse_MapFailure),
}
impl sdk__::typed::Encode for GetValidRootsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetValidRootsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetValidRootsResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetValidRootsResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetValidRootsResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetValidRootsResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetValidRootsResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetValidRootsResponse } }
pub static S__GetValidRootsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__107, &P__111);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetValidRootsResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 65536>,
}
impl sdk__::typed::Encode for GetValidRootsResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetValidRootsResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 65536>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetValidRootsResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetValidRootsResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetValidRootsResponse_MapValue } }
static S__GetValidRootsResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__113);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetValidRootsResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetValidRootsResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetValidRootsResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetValidRootsResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetValidRootsResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetValidRootsResponse_MapFailure } }
static S__GetValidRootsResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__114);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockKeystoreRequest {
}
impl sdk__::typed::Encode for LockKeystoreRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for LockKeystoreRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for LockKeystoreRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for LockKeystoreRequest { fn schema() -> &'static sdk__::schema::Node { &S__LockKeystoreRequest } }
pub static S__LockKeystoreRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__115);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockKeystoreResponse {
    MapValue(LockKeystoreResponse_MapValue),
    MapFailure(LockKeystoreResponse_MapFailure),
}
impl sdk__::typed::Encode for LockKeystoreResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for LockKeystoreResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__LockKeystoreResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<LockKeystoreResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<LockKeystoreResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for LockKeystoreResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for LockKeystoreResponse { fn schema() -> &'static sdk__::schema::Node { &S__LockKeystoreResponse } }
pub static S__LockKeystoreResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__116, &P__120);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockKeystoreResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for LockKeystoreResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for LockKeystoreResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for LockKeystoreResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for LockKeystoreResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__LockKeystoreResponse_MapValue } }
static S__LockKeystoreResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__122);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockKeystoreResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for LockKeystoreResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for LockKeystoreResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for LockKeystoreResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for LockKeystoreResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__LockKeystoreResponse_MapFailure } }
static S__LockKeystoreResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__123);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembershipStateChangedEvent {
    pub membership_hash: sdk__::typed::BoundedText<0, 130>,
    pub previous: sdk__::typed::BoundedText<0, 64>,
    pub registry_id: sdk__::typed::BoundedText<0, 256>,
    pub rln_identifier: sdk__::typed::BoundedText<0, 130>,
    pub state: sdk__::typed::BoundedText<1, 64>,
}
impl sdk__::typed::Encode for MembershipStateChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "state"); sdk__::cbor::write_text(s__, (&self.state).as_str()); sdk__::cbor::write_text(s__, "previous"); sdk__::cbor::write_text(s__, (&self.previous).as_str()); sdk__::cbor::write_text(s__, "registry_id"); sdk__::cbor::write_text(s__, (&self.registry_id).as_str()); sdk__::cbor::write_text(s__, "rln_identifier"); sdk__::cbor::write_text(s__, (&self.rln_identifier).as_str()); sdk__::cbor::write_text(s__, "membership_hash"); sdk__::cbor::write_text(s__, (&self.membership_hash).as_str());  } }
impl sdk__::typed::FromValid for MembershipStateChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { membership_hash: <sdk__::typed::BoundedText<0, 130>>::new((v__.get("membership_hash")?).as_str()?).ok()?, previous: <sdk__::typed::BoundedText<0, 64>>::new((v__.get("previous")?).as_str()?).ok()?, registry_id: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("registry_id")?).as_str()?).ok()?, rln_identifier: <sdk__::typed::BoundedText<0, 130>>::new((v__.get("rln_identifier")?).as_str()?).ok()?, state: <sdk__::typed::BoundedText<1, 64>>::new((v__.get("state")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for MembershipStateChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.membership_hash); sdk__::wipe::Wipe::wipe(&mut self.previous); sdk__::wipe::Wipe::wipe(&mut self.registry_id); sdk__::wipe::Wipe::wipe(&mut self.rln_identifier); sdk__::wipe::Wipe::wipe(&mut self.state); } }
impl sdk__::typed::Typed for MembershipStateChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__MembershipStateChangedEvent } }
impl sdk__::provider::Event for MembershipStateChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"rln.membership_state_changed_event"; }
pub static S__MembershipStateChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__129);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterMembershipRequest {
    pub options_json: sdk__::typed::BoundedText<0, 16384>,
    pub registry_id: RegistryId,
    pub rln_identifier_hex: RlnIdentifier,
}
impl sdk__::typed::Encode for RegisterMembershipRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__); sdk__::cbor::write_text(s__, "options_json"); sdk__::cbor::write_text(s__, (&self.options_json).as_str()); sdk__::cbor::write_text(s__, "rln_identifier_hex"); sdk__::typed::Encode::encode(&self.rln_identifier_hex, s__);  } }
impl sdk__::typed::FromValid for RegisterMembershipRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { options_json: <sdk__::typed::BoundedText<0, 16384>>::new((v__.get("options_json")?).as_str()?).ok()?, registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, rln_identifier_hex: <RlnIdentifier as sdk__::typed::FromValid>::from_valid(v__.get("rln_identifier_hex")?)?, }) } }
impl sdk__::wipe::Wipe for RegisterMembershipRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.options_json); sdk__::wipe::Wipe::wipe(&mut self.registry_id); sdk__::wipe::Wipe::wipe(&mut self.rln_identifier_hex); } }
impl sdk__::typed::Typed for RegisterMembershipRequest { fn schema() -> &'static sdk__::schema::Node { &S__RegisterMembershipRequest } }
pub static S__RegisterMembershipRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__131);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterMembershipResponse {
    MapValue(RegisterMembershipResponse_MapValue),
    MapFailure(RegisterMembershipResponse_MapFailure),
}
impl sdk__::typed::Encode for RegisterMembershipResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RegisterMembershipResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RegisterMembershipResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<RegisterMembershipResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<RegisterMembershipResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RegisterMembershipResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RegisterMembershipResponse { fn schema() -> &'static sdk__::schema::Node { &S__RegisterMembershipResponse } }
pub static S__RegisterMembershipResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__132, &P__136);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterMembershipResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 16384>,
}
impl sdk__::typed::Encode for RegisterMembershipResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for RegisterMembershipResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 16384>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for RegisterMembershipResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for RegisterMembershipResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__RegisterMembershipResponse_MapValue } }
static S__RegisterMembershipResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__138);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterMembershipResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for RegisterMembershipResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for RegisterMembershipResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for RegisterMembershipResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for RegisterMembershipResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__RegisterMembershipResponse_MapFailure } }
static S__RegisterMembershipResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__139);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryId(pub sdk__::typed::BoundedText<0, 256>);
impl sdk__::typed::Encode for RegistryId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for RegistryId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<0, 256>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for RegistryId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for RegistryId { fn schema() -> &'static sdk__::schema::Node { &S__RegistryId } }
pub static S__RegistryId: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RememberKeystorePasswordRequest {
}
impl sdk__::typed::Encode for RememberKeystorePasswordRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for RememberKeystorePasswordRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for RememberKeystorePasswordRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for RememberKeystorePasswordRequest { fn schema() -> &'static sdk__::schema::Node { &S__RememberKeystorePasswordRequest } }
pub static S__RememberKeystorePasswordRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__140);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RememberKeystorePasswordResponse {
    MapValue(RememberKeystorePasswordResponse_MapValue),
    MapFailure(RememberKeystorePasswordResponse_MapFailure),
}
impl sdk__::typed::Encode for RememberKeystorePasswordResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RememberKeystorePasswordResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RememberKeystorePasswordResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<RememberKeystorePasswordResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<RememberKeystorePasswordResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RememberKeystorePasswordResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RememberKeystorePasswordResponse { fn schema() -> &'static sdk__::schema::Node { &S__RememberKeystorePasswordResponse } }
pub static S__RememberKeystorePasswordResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__141, &P__145);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RememberKeystorePasswordResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for RememberKeystorePasswordResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for RememberKeystorePasswordResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for RememberKeystorePasswordResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for RememberKeystorePasswordResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__RememberKeystorePasswordResponse_MapValue } }
static S__RememberKeystorePasswordResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__147);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RememberKeystorePasswordResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for RememberKeystorePasswordResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for RememberKeystorePasswordResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for RememberKeystorePasswordResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for RememberKeystorePasswordResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__RememberKeystorePasswordResponse_MapFailure } }
static S__RememberKeystorePasswordResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__148);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RlnIdentifier(pub sdk__::typed::BoundedText<0, 130>);
impl sdk__::typed::Encode for RlnIdentifier { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for RlnIdentifier { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<0, 130>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for RlnIdentifier { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for RlnIdentifier { fn schema() -> &'static sdk__::schema::Node { &S__RlnIdentifier } }
pub static S__RlnIdentifier: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 130 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectMembershipRequest {
    pub registry_id: RegistryId,
    pub rln_identifier_hex: RlnIdentifier,
    pub selector_json: sdk__::typed::BoundedText<0, 4096>,
}
impl sdk__::typed::Encode for SelectMembershipRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__); sdk__::cbor::write_text(s__, "selector_json"); sdk__::cbor::write_text(s__, (&self.selector_json).as_str()); sdk__::cbor::write_text(s__, "rln_identifier_hex"); sdk__::typed::Encode::encode(&self.rln_identifier_hex, s__);  } }
impl sdk__::typed::FromValid for SelectMembershipRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, rln_identifier_hex: <RlnIdentifier as sdk__::typed::FromValid>::from_valid(v__.get("rln_identifier_hex")?)?, selector_json: <sdk__::typed::BoundedText<0, 4096>>::new((v__.get("selector_json")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SelectMembershipRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.registry_id); sdk__::wipe::Wipe::wipe(&mut self.rln_identifier_hex); sdk__::wipe::Wipe::wipe(&mut self.selector_json); } }
impl sdk__::typed::Typed for SelectMembershipRequest { fn schema() -> &'static sdk__::schema::Node { &S__SelectMembershipRequest } }
pub static S__SelectMembershipRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__150);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectMembershipResponse {
    MapValue(SelectMembershipResponse_MapValue),
    MapFailure(SelectMembershipResponse_MapFailure),
}
impl sdk__::typed::Encode for SelectMembershipResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for SelectMembershipResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__SelectMembershipResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<SelectMembershipResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<SelectMembershipResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for SelectMembershipResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for SelectMembershipResponse { fn schema() -> &'static sdk__::schema::Node { &S__SelectMembershipResponse } }
pub static S__SelectMembershipResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__151, &P__155);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectMembershipResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 16384>,
}
impl sdk__::typed::Encode for SelectMembershipResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for SelectMembershipResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 16384>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SelectMembershipResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for SelectMembershipResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__SelectMembershipResponse_MapValue } }
static S__SelectMembershipResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__157);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectMembershipResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for SelectMembershipResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for SelectMembershipResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for SelectMembershipResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for SelectMembershipResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__SelectMembershipResponse_MapFailure } }
static S__SelectMembershipResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__158);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timestamp(pub sdk__::typed::BoundedText<0, 32>);
impl sdk__::typed::Encode for Timestamp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Timestamp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<0, 32>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Timestamp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Timestamp { fn schema() -> &'static sdk__::schema::Node { &S__Timestamp } }
pub static S__Timestamp: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 32 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnlockKeystoreAutoRequest {
}
impl sdk__::typed::Encode for UnlockKeystoreAutoRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for UnlockKeystoreAutoRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for UnlockKeystoreAutoRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for UnlockKeystoreAutoRequest { fn schema() -> &'static sdk__::schema::Node { &S__UnlockKeystoreAutoRequest } }
pub static S__UnlockKeystoreAutoRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__159);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnlockKeystoreAutoResponse {
    MapValue(UnlockKeystoreAutoResponse_MapValue),
    MapFailure(UnlockKeystoreAutoResponse_MapFailure),
}
impl sdk__::typed::Encode for UnlockKeystoreAutoResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for UnlockKeystoreAutoResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__UnlockKeystoreAutoResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<UnlockKeystoreAutoResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<UnlockKeystoreAutoResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for UnlockKeystoreAutoResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for UnlockKeystoreAutoResponse { fn schema() -> &'static sdk__::schema::Node { &S__UnlockKeystoreAutoResponse } }
pub static S__UnlockKeystoreAutoResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__160, &P__164);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnlockKeystoreAutoResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for UnlockKeystoreAutoResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for UnlockKeystoreAutoResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for UnlockKeystoreAutoResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for UnlockKeystoreAutoResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__UnlockKeystoreAutoResponse_MapValue } }
static S__UnlockKeystoreAutoResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__166);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnlockKeystoreAutoResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for UnlockKeystoreAutoResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for UnlockKeystoreAutoResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for UnlockKeystoreAutoResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for UnlockKeystoreAutoResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__UnlockKeystoreAutoResponse_MapFailure } }
static S__UnlockKeystoreAutoResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__167);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnlockKeystoreRequest {
    pub password: sdk__::typed::BoundedText<0, 1024>,
}
impl sdk__::typed::Encode for UnlockKeystoreRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "password"); sdk__::cbor::write_text(s__, (&self.password).as_str());  } }
impl sdk__::typed::FromValid for UnlockKeystoreRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { password: <sdk__::typed::BoundedText<0, 1024>>::new((v__.get("password")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for UnlockKeystoreRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.password); } }
impl sdk__::typed::Typed for UnlockKeystoreRequest { fn schema() -> &'static sdk__::schema::Node { &S__UnlockKeystoreRequest } }
pub static S__UnlockKeystoreRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__169);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnlockKeystoreResponse {
    MapValue(UnlockKeystoreResponse_MapValue),
    MapFailure(UnlockKeystoreResponse_MapFailure),
}
impl sdk__::typed::Encode for UnlockKeystoreResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for UnlockKeystoreResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__UnlockKeystoreResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<UnlockKeystoreResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<UnlockKeystoreResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for UnlockKeystoreResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for UnlockKeystoreResponse { fn schema() -> &'static sdk__::schema::Node { &S__UnlockKeystoreResponse } }
pub static S__UnlockKeystoreResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__170, &P__174);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnlockKeystoreResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for UnlockKeystoreResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for UnlockKeystoreResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for UnlockKeystoreResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for UnlockKeystoreResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__UnlockKeystoreResponse_MapValue } }
static S__UnlockKeystoreResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__176);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnlockKeystoreResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for UnlockKeystoreResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for UnlockKeystoreResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for UnlockKeystoreResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for UnlockKeystoreResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__UnlockKeystoreResponse_MapFailure } }
static S__UnlockKeystoreResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__177);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidateProofRequest {
    pub proof_json: sdk__::typed::BoundedText<0, 16384>,
    pub registry_id: RegistryId,
    pub rln_identifier_hex: RlnIdentifier,
    pub signal_hex: sdk__::typed::BoundedText<0, 2097152>,
    pub timestamp: Timestamp,
}
impl sdk__::typed::Encode for ValidateProofRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "timestamp"); sdk__::typed::Encode::encode(&self.timestamp, s__); sdk__::cbor::write_text(s__, "proof_json"); sdk__::cbor::write_text(s__, (&self.proof_json).as_str()); sdk__::cbor::write_text(s__, "signal_hex"); sdk__::cbor::write_text(s__, (&self.signal_hex).as_str()); sdk__::cbor::write_text(s__, "registry_id"); sdk__::typed::Encode::encode(&self.registry_id, s__); sdk__::cbor::write_text(s__, "rln_identifier_hex"); sdk__::typed::Encode::encode(&self.rln_identifier_hex, s__);  } }
impl sdk__::typed::FromValid for ValidateProofRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { proof_json: <sdk__::typed::BoundedText<0, 16384>>::new((v__.get("proof_json")?).as_str()?).ok()?, registry_id: <RegistryId as sdk__::typed::FromValid>::from_valid(v__.get("registry_id")?)?, rln_identifier_hex: <RlnIdentifier as sdk__::typed::FromValid>::from_valid(v__.get("rln_identifier_hex")?)?, signal_hex: <sdk__::typed::BoundedText<0, 2097152>>::new((v__.get("signal_hex")?).as_str()?).ok()?, timestamp: <Timestamp as sdk__::typed::FromValid>::from_valid(v__.get("timestamp")?)?, }) } }
impl sdk__::wipe::Wipe for ValidateProofRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.proof_json); sdk__::wipe::Wipe::wipe(&mut self.registry_id); sdk__::wipe::Wipe::wipe(&mut self.rln_identifier_hex); sdk__::wipe::Wipe::wipe(&mut self.signal_hex); sdk__::wipe::Wipe::wipe(&mut self.timestamp); } }
impl sdk__::typed::Typed for ValidateProofRequest { fn schema() -> &'static sdk__::schema::Node { &S__ValidateProofRequest } }
pub static S__ValidateProofRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__180);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValidateProofResponse {
    MapValue(ValidateProofResponse_MapValue),
    MapFailure(ValidateProofResponse_MapFailure),
}
impl sdk__::typed::Encode for ValidateProofResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ValidateProofResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ValidateProofResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<ValidateProofResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<ValidateProofResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ValidateProofResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ValidateProofResponse { fn schema() -> &'static sdk__::schema::Node { &S__ValidateProofResponse } }
pub static S__ValidateProofResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__181, &P__185);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidateProofResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 16384>,
}
impl sdk__::typed::Encode for ValidateProofResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for ValidateProofResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 16384>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ValidateProofResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for ValidateProofResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__ValidateProofResponse_MapValue } }
static S__ValidateProofResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__187);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidateProofResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for ValidateProofResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for ValidateProofResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for ValidateProofResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for ValidateProofResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__ValidateProofResponse_MapFailure } }
static S__ValidateProofResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__188);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1024 });
static F__2: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "class", optional: false, node: &S__FailureClass }, sdk__::schema::Field { name: "kind", optional: false, node: &S__FailureKind }, sdk__::schema::Field { name: "message", optional: true, node: &N__1 }];
static N__3: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not_ready"));
static N__4: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("permanent"));
static N__5: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("transient"));
static N__6: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("budget_exhausted"));
static I__7: [&sdk__::schema::Node; 4] = [&N__3, &N__4, &N__5, &N__6];
static P__8: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__9: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__10: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__11: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__12: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not_ready")), next: ::core::option::Option::Some(&P__8) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("permanent")), next: ::core::option::Option::Some(&P__9) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("transient")), next: ::core::option::Option::Some(&P__10) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("budget_exhausted")), next: ::core::option::Option::Some(&P__11) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__12);
static N__14: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("locked"));
static N__15: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("internal"));
static N__16: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("stopping"));
static N__17: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not_ready"));
static N__18: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("permanent"));
static N__19: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("too_large"));
static N__20: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("transient"));
static N__21: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("bad_password"));
static N__22: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("malformed_reply"));
static N__23: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("budget_exhausted"));
static N__24: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("invalid_argument"));
static N__25: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("provider_failure"));
static N__26: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unknown_registry"));
static N__27: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unknown_membership"));
static N__28: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ambiguous_selection"));
static N__29: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("keychain_unavailable"));
static N__30: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("no_usable_membership"));
static I__31: [&sdk__::schema::Node; 17] = [&N__14, &N__15, &N__16, &N__17, &N__18, &N__19, &N__20, &N__21, &N__22, &N__23, &N__24, &N__25, &N__26, &N__27, &N__28, &N__29, &N__30];
static P__32: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__33: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__34: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__35: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__36: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__37: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__38: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static P__39: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static P__40: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(8);
static P__41: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(9);
static P__42: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(10);
static P__43: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(11);
static P__44: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(12);
static P__45: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(13);
static P__46: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(14);
static P__47: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(15);
static P__48: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(16);
static B__49: [sdk__::schema::Branch; 19] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("locked")), next: ::core::option::Option::Some(&P__32) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("internal")), next: ::core::option::Option::Some(&P__33) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("stopping")), next: ::core::option::Option::Some(&P__34) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not_ready")), next: ::core::option::Option::Some(&P__35) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("permanent")), next: ::core::option::Option::Some(&P__36) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("too_large")), next: ::core::option::Option::Some(&P__37) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("transient")), next: ::core::option::Option::Some(&P__38) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("bad_password")), next: ::core::option::Option::Some(&P__39) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("malformed_reply")), next: ::core::option::Option::Some(&P__40) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("budget_exhausted")), next: ::core::option::Option::Some(&P__41) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("invalid_argument")), next: ::core::option::Option::Some(&P__42) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("provider_failure")), next: ::core::option::Option::Some(&P__43) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unknown_registry")), next: ::core::option::Option::Some(&P__44) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unknown_membership")), next: ::core::option::Option::Some(&P__45) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("ambiguous_selection")), next: ::core::option::Option::Some(&P__46) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("keychain_unavailable")), next: ::core::option::Option::Some(&P__47) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("no_usable_membership")), next: ::core::option::Option::Some(&P__48) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__50: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__49);
static N__51: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 2097152 });
static F__52: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }, sdk__::schema::Field { name: "rln_identifier_hex", optional: false, node: &S__RlnIdentifier }, sdk__::schema::Field { name: "signal_hex", optional: false, node: &N__51 }, sdk__::schema::Field { name: "timestamp", optional: false, node: &S__Timestamp }];
static I__53: [&sdk__::schema::Node; 2] = [&S__GenerateProofResponse_MapValue, &S__GenerateProofResponse_MapFailure];
static P__54: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__55: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__56: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__54) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__55) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__57: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__56);
static N__58: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 16384 });
static F__59: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__58 }];
static F__60: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__61: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }, sdk__::schema::Field { name: "rln_identifier_hex", optional: false, node: &S__RlnIdentifier }, sdk__::schema::Field { name: "timestamp", optional: false, node: &S__Timestamp }];
static I__62: [&sdk__::schema::Node; 2] = [&S__GetEpochQuotaResponse_MapValue, &S__GetEpochQuotaResponse_MapFailure];
static P__63: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__64: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__65: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__63) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__64) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__66: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__65);
static N__67: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__68: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__67 }];
static F__69: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__70: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }, sdk__::schema::Field { name: "rln_identifier_hex", optional: false, node: &S__RlnIdentifier }];
static I__71: [&sdk__::schema::Node; 2] = [&S__GetMembershipStateResponse_MapValue, &S__GetMembershipStateResponse_MapFailure];
static P__72: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__73: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__74: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__72) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__73) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__75: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__74);
static N__76: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__77: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__76 }];
static F__78: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__79: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }];
static I__80: [&sdk__::schema::Node; 2] = [&S__GetMembershipsResponse_MapValue, &S__GetMembershipsResponse_MapFailure];
static P__81: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__82: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__83: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__81) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__82) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__84: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__83);
static N__85: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1048576 });
static F__86: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__85 }];
static F__87: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__88: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "leaf_index", optional: false, node: &sdk__::schema::INT64 }, sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }];
static I__89: [&sdk__::schema::Node; 2] = [&S__GetMerkleProofResponse_MapValue, &S__GetMerkleProofResponse_MapFailure];
static P__90: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__91: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__92: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__90) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__91) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__93: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__92);
static N__94: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 262144 });
static F__95: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__94 }];
static F__96: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__97: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }, sdk__::schema::Field { name: "rln_identifier_hex", optional: false, node: &S__RlnIdentifier }];
static I__98: [&sdk__::schema::Node; 2] = [&S__GetRegistryParametersResponse_MapValue, &S__GetRegistryParametersResponse_MapFailure];
static P__99: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__100: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__101: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__99) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__100) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__102: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__101);
static N__103: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__104: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__103 }];
static F__105: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__106: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }];
static I__107: [&sdk__::schema::Node; 2] = [&S__GetValidRootsResponse_MapValue, &S__GetValidRootsResponse_MapFailure];
static P__108: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__109: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__110: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__108) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__109) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__111: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__110);
static N__112: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 65536 });
static F__113: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__112 }];
static F__114: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__115: [sdk__::schema::Field; 0] = [];
static I__116: [&sdk__::schema::Node; 2] = [&S__LockKeystoreResponse_MapValue, &S__LockKeystoreResponse_MapFailure];
static P__117: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__118: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__119: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__117) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__118) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__120: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__119);
static N__121: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__122: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__121 }];
static F__123: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__124: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 130 });
static N__125: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 64 });
static N__126: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static N__127: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 130 });
static N__128: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__129: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "membership_hash", optional: false, node: &N__124 }, sdk__::schema::Field { name: "previous", optional: false, node: &N__125 }, sdk__::schema::Field { name: "registry_id", optional: false, node: &N__126 }, sdk__::schema::Field { name: "rln_identifier", optional: false, node: &N__127 }, sdk__::schema::Field { name: "state", optional: false, node: &N__128 }];
static N__130: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 16384 });
static F__131: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "options_json", optional: false, node: &N__130 }, sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }, sdk__::schema::Field { name: "rln_identifier_hex", optional: false, node: &S__RlnIdentifier }];
static I__132: [&sdk__::schema::Node; 2] = [&S__RegisterMembershipResponse_MapValue, &S__RegisterMembershipResponse_MapFailure];
static P__133: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__134: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__135: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__133) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__134) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__136: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__135);
static N__137: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 16384 });
static F__138: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__137 }];
static F__139: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__140: [sdk__::schema::Field; 0] = [];
static I__141: [&sdk__::schema::Node; 2] = [&S__RememberKeystorePasswordResponse_MapValue, &S__RememberKeystorePasswordResponse_MapFailure];
static P__142: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__143: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__144: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__142) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__143) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__145: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__144);
static N__146: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__147: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__146 }];
static F__148: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__149: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 4096 });
static F__150: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }, sdk__::schema::Field { name: "rln_identifier_hex", optional: false, node: &S__RlnIdentifier }, sdk__::schema::Field { name: "selector_json", optional: false, node: &N__149 }];
static I__151: [&sdk__::schema::Node; 2] = [&S__SelectMembershipResponse_MapValue, &S__SelectMembershipResponse_MapFailure];
static P__152: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__153: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__154: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__152) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__153) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__155: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__154);
static N__156: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 16384 });
static F__157: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__156 }];
static F__158: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__159: [sdk__::schema::Field; 0] = [];
static I__160: [&sdk__::schema::Node; 2] = [&S__UnlockKeystoreAutoResponse_MapValue, &S__UnlockKeystoreAutoResponse_MapFailure];
static P__161: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__162: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__163: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__161) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__162) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__164: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__163);
static N__165: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__166: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__165 }];
static F__167: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__168: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 1024 });
static F__169: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "password", optional: false, node: &N__168 }];
static I__170: [&sdk__::schema::Node; 2] = [&S__UnlockKeystoreResponse_MapValue, &S__UnlockKeystoreResponse_MapFailure];
static P__171: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__172: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__173: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__171) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__172) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__174: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__173);
static N__175: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__176: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__175 }];
static F__177: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__178: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 16384 });
static N__179: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 2097152 });
static F__180: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "proof_json", optional: false, node: &N__178 }, sdk__::schema::Field { name: "registry_id", optional: false, node: &S__RegistryId }, sdk__::schema::Field { name: "rln_identifier_hex", optional: false, node: &S__RlnIdentifier }, sdk__::schema::Field { name: "signal_hex", optional: false, node: &N__179 }, sdk__::schema::Field { name: "timestamp", optional: false, node: &S__Timestamp }];
static I__181: [&sdk__::schema::Node; 2] = [&S__ValidateProofResponse_MapValue, &S__ValidateProofResponse_MapFailure];
static P__182: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__183: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__184: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__182) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__183) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__185: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__184);
static N__186: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 16384 });
static F__187: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__186 }];
static F__188: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
}
/// The module's configuration types and commitment roots (CONFIG §2, §6).
#[rustfmt::skip]
pub mod configuration {
pub static ROOTS: ::logos_sdk::provider::ConfigurationRoots = ::logos_sdk::provider::ConfigurationRoots { schema_root: [0xaa, 0xce, 0xfa, 0xf0, 0xdc, 0x42, 0x3b, 0x39, 0xca, 0xb8, 0x41, 0xc4, 0xa9, 0xb4, 0x37, 0x90, 0x61, 0xec, 0xf5, 0x56, 0xd1, 0xec, 0x38, 0xf2, 0x8c, 0x3d, 0xf7, 0x97, 0xcd, 0xe6, 0x1b, 0x4a], subtree_root: [0x43, 0xa2, 0xc7, 0x8d, 0x6c, 0x1e, 0x4a, 0x79, 0xa8, 0x64, 0x83, 0x19, 0x79, 0xb9, 0xdf, 0x8d, 0xb3, 0x23, 0x22, 0x7a, 0x34, 0x21, 0xea, 0x58, 0x03, 0x92, 0x15, 0x8f, 0x95, 0xae, 0x41, 0xc1] };
#[rustfmt::skip]
pub mod rln {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigLog {
    pub level: ::core::option::Option<ConfigLogLevel>,
}
impl sdk__::typed::Encode for ConfigLog { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.level.is_some())); if let ::core::option::Option::Some(x1__) = &self.level { sdk__::cbor::write_text(s__, "level"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ConfigLog { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { level: match v__.get("level") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ConfigLogLevel as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ConfigLog { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.level { sdk__::wipe::Wipe::wipe(x1__); } self.level = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ConfigLog { fn schema() -> &'static sdk__::schema::Node { &S__ConfigLog } }
pub static S__ConfigLog: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigLogLevel {
    Arm0,
    Arm1,
    Arm2,
    Arm3,
    Arm4,
    Arm5,
    Arm6,
    Arm7,
}
impl sdk__::typed::Encode for ConfigLogLevel { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Arm0 => { sdk__::cbor::write_text(s__, "info"); } Self::Arm1 => { sdk__::cbor::write_text(s__, "none"); } Self::Arm2 => { sdk__::cbor::write_text(s__, "warn"); } Self::Arm3 => { sdk__::cbor::write_text(s__, "debug"); } Self::Arm4 => { sdk__::cbor::write_text(s__, "error"); } Self::Arm5 => { sdk__::cbor::write_text(s__, "fatal"); } Self::Arm6 => { sdk__::cbor::write_text(s__, "trace"); } Self::Arm7 => { sdk__::cbor::write_text(s__, "notice"); } } } }
impl sdk__::typed::FromValid for ConfigLogLevel { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ConfigLogLevel, v__)? { 0 => ::core::option::Option::Some(Self::Arm0), 1 => ::core::option::Option::Some(Self::Arm1), 2 => ::core::option::Option::Some(Self::Arm2), 3 => ::core::option::Option::Some(Self::Arm3), 4 => ::core::option::Option::Some(Self::Arm4), 5 => ::core::option::Option::Some(Self::Arm5), 6 => ::core::option::Option::Some(Self::Arm6), 7 => ::core::option::Option::Some(Self::Arm7), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ConfigLogLevel { fn wipe(&mut self) { match self { Self::Arm0 => {} Self::Arm1 => {} Self::Arm2 => {} Self::Arm3 => {} Self::Arm4 => {} Self::Arm5 => {} Self::Arm6 => {} Self::Arm7 => {} }} }
impl sdk__::typed::Typed for ConfigLogLevel { fn schema() -> &'static sdk__::schema::Node { &S__ConfigLogLevel } }
pub static S__ConfigLogLevel: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__10, &P__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigRegistry {
    pub epoch_size_sec: ::core::option::Option<u32>,
    pub max_epoch_gap: ::core::option::Option<u32>,
    pub registry_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for ConfigRegistry { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.epoch_size_sec.is_some()) + usize::from(self.max_epoch_gap.is_some())); sdk__::cbor::write_text(s__, "registry_id"); sdk__::cbor::write_text(s__, (&self.registry_id).as_str()); if let ::core::option::Option::Some(x1__) = &self.max_epoch_gap { sdk__::cbor::write_text(s__, "max_epoch_gap"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.epoch_size_sec { sdk__::cbor::write_text(s__, "epoch_size_sec"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); }  } }
impl sdk__::typed::FromValid for ConfigRegistry { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { epoch_size_sec: match v__.get("epoch_size_sec") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, max_epoch_gap: match v__.get("max_epoch_gap") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, registry_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("registry_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ConfigRegistry { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.epoch_size_sec { sdk__::wipe::Wipe::wipe(x1__); } self.epoch_size_sec = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.max_epoch_gap { sdk__::wipe::Wipe::wipe(x1__); } self.max_epoch_gap = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.registry_id); } }
impl sdk__::typed::Typed for ConfigRegistry { fn schema() -> &'static sdk__::schema::Node { &S__ConfigRegistry } }
pub static S__ConfigRegistry: sdk__::schema::Node = sdk__::schema::Node::Map(&F__22);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    pub epoch_size_sec: u32,
    pub log: ::core::option::Option<ConfigLog>,
    pub max_epoch_gap: ::core::option::Option<u32>,
    pub provision: bool,
    pub rate_limit: ::core::option::Option<u32>,
    pub registries: ::core::option::Option<::std::vec::Vec<ConfigRegistry>>,
}
impl sdk__::typed::Encode for Configuration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.log.is_some()) + usize::from(self.max_epoch_gap.is_some()) + usize::from(self.rate_limit.is_some()) + usize::from(self.registries.is_some())); if let ::core::option::Option::Some(x1__) = &self.log { sdk__::cbor::write_text(s__, "log"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "provision"); sdk__::cbor::write_bool(s__, *(&self.provision)); if let ::core::option::Option::Some(x1__) = &self.rate_limit { sdk__::cbor::write_text(s__, "rate_limit"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.registries { sdk__::cbor::write_text(s__, "registries"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::typed::Encode::encode(x2__, s__); } } } if let ::core::option::Option::Some(x1__) = &self.max_epoch_gap { sdk__::cbor::write_text(s__, "max_epoch_gap"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } sdk__::cbor::write_text(s__, "epoch_size_sec"); sdk__::cbor::write_uint(s__, u64::from(*(&self.epoch_size_sec)));  } }
impl sdk__::typed::FromValid for Configuration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { epoch_size_sec: <u32>::try_from((v__.get("epoch_size_sec")?).as_u64()?).ok()?, log: match v__.get("log") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ConfigLog as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, max_epoch_gap: match v__.get("max_epoch_gap") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, provision: (v__.get("provision")?).as_bool()?, rate_limit: match v__.get("rate_limit") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, registries: match v__.get("registries") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<ConfigRegistry> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<ConfigRegistry as sdk__::typed::FromValid>::from_valid(x2__)?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Configuration { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.epoch_size_sec); if let ::core::option::Option::Some(x1__) = &mut self.log { sdk__::wipe::Wipe::wipe(x1__); } self.log = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.max_epoch_gap { sdk__::wipe::Wipe::wipe(x1__); } self.max_epoch_gap = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.provision); if let ::core::option::Option::Some(x1__) = &mut self.rate_limit { sdk__::wipe::Wipe::wipe(x1__); } self.rate_limit = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.registries { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.registries = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Configuration { fn schema() -> &'static sdk__::schema::Node { &S__Configuration } }
pub static S__Configuration: sdk__::schema::Node = sdk__::schema::Node::Map(&F__24);
static F__1: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "level", optional: true, node: &S__ConfigLogLevel }];
static N__2: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("info"));
static N__3: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("none"));
static N__4: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("warn"));
static N__5: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("debug"));
static N__6: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("error"));
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("fatal"));
static N__8: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("trace"));
static N__9: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("notice"));
static I__10: [&sdk__::schema::Node; 8] = [&N__2, &N__3, &N__4, &N__5, &N__6, &N__7, &N__8, &N__9];
static P__11: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__16: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__17: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static P__18: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static B__19: [sdk__::schema::Branch; 10] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("info")), next: ::core::option::Option::Some(&P__11) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("none")), next: ::core::option::Option::Some(&P__12) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("warn")), next: ::core::option::Option::Some(&P__13) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("debug")), next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("error")), next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("fatal")), next: ::core::option::Option::Some(&P__16) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("trace")), next: ::core::option::Option::Some(&P__17) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("notice")), next: ::core::option::Option::Some(&P__18) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__20: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__19);
static N__21: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__22: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "epoch_size_sec", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "max_epoch_gap", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "registry_id", optional: false, node: &N__21 }];
static N__23: sdk__::schema::Node = sdk__::schema::Node::List(&S__ConfigRegistry);
static F__24: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "epoch_size_sec", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "log", optional: true, node: &S__ConfigLog }, sdk__::schema::Field { name: "max_epoch_gap", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "provision", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "rate_limit", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "registries", optional: true, node: &N__23 }];
}
}
/// The C mirror of rln_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tstr_size_0_1024_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_130_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_16384_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_2097152_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_256_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_32_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_4096_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_64_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_1024_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_1048576_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_16384_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_262144_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_4096_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_64_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_65536_t = *const ::std::ffi::c_char;
pub type logos_rln_Failure_class_KIND_t = u32;
pub const LOGOS_ARM_rln_Failure_class_CASE_Budget_exhausted: logos_rln_Failure_class_KIND_t = 0;
pub const LOGOS_ARM_rln_Failure_class_CASE_Not_ready: logos_rln_Failure_class_KIND_t = 1;
pub const LOGOS_ARM_rln_Failure_class_CASE_Permanent: logos_rln_Failure_class_KIND_t = 2;
pub const LOGOS_ARM_rln_Failure_class_CASE_Transient: logos_rln_Failure_class_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Failure_class_t {
    pub kind: logos_rln_Failure_class_KIND_t,
}
pub type logos_rln_Failure_kind_KIND_t = u32;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Ambiguous_selection: logos_rln_Failure_kind_KIND_t = 0;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Bad_password: logos_rln_Failure_kind_KIND_t = 1;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Budget_exhausted: logos_rln_Failure_kind_KIND_t = 2;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Internal: logos_rln_Failure_kind_KIND_t = 3;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Invalid_argument: logos_rln_Failure_kind_KIND_t = 4;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Keychain_unavailable: logos_rln_Failure_kind_KIND_t = 5;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Locked: logos_rln_Failure_kind_KIND_t = 6;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Malformed_reply: logos_rln_Failure_kind_KIND_t = 7;
pub const LOGOS_ARM_rln_Failure_kind_CASE_No_usable_membership: logos_rln_Failure_kind_KIND_t = 8;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Not_ready: logos_rln_Failure_kind_KIND_t = 9;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Permanent: logos_rln_Failure_kind_KIND_t = 10;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Provider_failure: logos_rln_Failure_kind_KIND_t = 11;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Stopping: logos_rln_Failure_kind_KIND_t = 12;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Too_large: logos_rln_Failure_kind_KIND_t = 13;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Transient: logos_rln_Failure_kind_KIND_t = 14;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Unknown_membership: logos_rln_Failure_kind_KIND_t = 15;
pub const LOGOS_ARM_rln_Failure_kind_CASE_Unknown_registry: logos_rln_Failure_kind_KIND_t = 16;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Failure_kind_t {
    pub kind: logos_rln_Failure_kind_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Generate_proof_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_16384_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_epoch_quota_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_membership_state_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_memberships_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_1048576_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_merkle_proof_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_262144_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_registry_parameters_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_valid_roots_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_65536_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Lock_keystore_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Membership_state_changed_event_t {
    pub membership_hash: logos_tstr_size_0_130_t,
    pub previous: logos_tstr_size_0_64_t,
    pub registry_id: logos_tstr_size_0_256_t,
    pub rln_identifier: logos_tstr_size_0_130_t,
    pub state: logos_tstr_size_1_64_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Register_membership_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_16384_t,
}
pub type logos_rln_Registry_id_t = logos_tstr_size_0_256_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Remember_keystore_password_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
pub type logos_rln_Rln_identifier_t = logos_tstr_size_0_130_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Select_membership_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_16384_t,
}
pub type logos_rln_Timestamp_t = logos_tstr_size_0_32_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Unlock_keystore_auto_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Unlock_keystore_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Validate_proof_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_16384_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Failure_t {
    pub class_: logos_rln_Failure_class_t,
    pub kind: logos_rln_Failure_kind_t,
    pub has_message: bool,
    pub message: logos_tstr_size_1_1024_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Generate_proof_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_epoch_quota_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_membership_state_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_memberships_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_merkle_proof_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_registry_parameters_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_valid_roots_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Lock_keystore_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Register_membership_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Remember_keystore_password_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Select_membership_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Unlock_keystore_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Validate_proof_response_AR_Map_failure_t {
    pub failure: logos_rln_Failure_t,
}
pub type logos_rln_Generate_proof_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Generate_proof_response_CASE_Map_failure: logos_rln_Generate_proof_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Generate_proof_response_CASE_Map_value: logos_rln_Generate_proof_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Generate_proof_response_t_value {
    pub arm_Map_failure: logos_rln_Generate_proof_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Generate_proof_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Generate_proof_response_t {
    pub kind: logos_rln_Generate_proof_response_KIND_t,
    pub value: logos_rln_Generate_proof_response_t_value,
}
pub type logos_rln_Get_epoch_quota_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Get_epoch_quota_response_CASE_Map_failure: logos_rln_Get_epoch_quota_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Get_epoch_quota_response_CASE_Map_value: logos_rln_Get_epoch_quota_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Get_epoch_quota_response_t_value {
    pub arm_Map_failure: logos_rln_Get_epoch_quota_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Get_epoch_quota_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_epoch_quota_response_t {
    pub kind: logos_rln_Get_epoch_quota_response_KIND_t,
    pub value: logos_rln_Get_epoch_quota_response_t_value,
}
pub type logos_rln_Get_membership_state_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Get_membership_state_response_CASE_Map_failure: logos_rln_Get_membership_state_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Get_membership_state_response_CASE_Map_value: logos_rln_Get_membership_state_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Get_membership_state_response_t_value {
    pub arm_Map_failure: logos_rln_Get_membership_state_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Get_membership_state_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_membership_state_response_t {
    pub kind: logos_rln_Get_membership_state_response_KIND_t,
    pub value: logos_rln_Get_membership_state_response_t_value,
}
pub type logos_rln_Get_memberships_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Get_memberships_response_CASE_Map_failure: logos_rln_Get_memberships_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Get_memberships_response_CASE_Map_value: logos_rln_Get_memberships_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Get_memberships_response_t_value {
    pub arm_Map_failure: logos_rln_Get_memberships_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Get_memberships_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_memberships_response_t {
    pub kind: logos_rln_Get_memberships_response_KIND_t,
    pub value: logos_rln_Get_memberships_response_t_value,
}
pub type logos_rln_Get_merkle_proof_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Get_merkle_proof_response_CASE_Map_failure: logos_rln_Get_merkle_proof_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Get_merkle_proof_response_CASE_Map_value: logos_rln_Get_merkle_proof_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Get_merkle_proof_response_t_value {
    pub arm_Map_failure: logos_rln_Get_merkle_proof_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Get_merkle_proof_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_merkle_proof_response_t {
    pub kind: logos_rln_Get_merkle_proof_response_KIND_t,
    pub value: logos_rln_Get_merkle_proof_response_t_value,
}
pub type logos_rln_Get_registry_parameters_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Get_registry_parameters_response_CASE_Map_failure: logos_rln_Get_registry_parameters_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Get_registry_parameters_response_CASE_Map_value: logos_rln_Get_registry_parameters_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Get_registry_parameters_response_t_value {
    pub arm_Map_failure: logos_rln_Get_registry_parameters_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Get_registry_parameters_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_registry_parameters_response_t {
    pub kind: logos_rln_Get_registry_parameters_response_KIND_t,
    pub value: logos_rln_Get_registry_parameters_response_t_value,
}
pub type logos_rln_Get_valid_roots_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Get_valid_roots_response_CASE_Map_failure: logos_rln_Get_valid_roots_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Get_valid_roots_response_CASE_Map_value: logos_rln_Get_valid_roots_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Get_valid_roots_response_t_value {
    pub arm_Map_failure: logos_rln_Get_valid_roots_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Get_valid_roots_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Get_valid_roots_response_t {
    pub kind: logos_rln_Get_valid_roots_response_KIND_t,
    pub value: logos_rln_Get_valid_roots_response_t_value,
}
pub type logos_rln_Lock_keystore_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Lock_keystore_response_CASE_Map_failure: logos_rln_Lock_keystore_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Lock_keystore_response_CASE_Map_value: logos_rln_Lock_keystore_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Lock_keystore_response_t_value {
    pub arm_Map_failure: logos_rln_Lock_keystore_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Lock_keystore_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Lock_keystore_response_t {
    pub kind: logos_rln_Lock_keystore_response_KIND_t,
    pub value: logos_rln_Lock_keystore_response_t_value,
}
pub type logos_rln_Register_membership_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Register_membership_response_CASE_Map_failure: logos_rln_Register_membership_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Register_membership_response_CASE_Map_value: logos_rln_Register_membership_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Register_membership_response_t_value {
    pub arm_Map_failure: logos_rln_Register_membership_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Register_membership_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Register_membership_response_t {
    pub kind: logos_rln_Register_membership_response_KIND_t,
    pub value: logos_rln_Register_membership_response_t_value,
}
pub type logos_rln_Remember_keystore_password_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Remember_keystore_password_response_CASE_Map_failure: logos_rln_Remember_keystore_password_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Remember_keystore_password_response_CASE_Map_value: logos_rln_Remember_keystore_password_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Remember_keystore_password_response_t_value {
    pub arm_Map_failure: logos_rln_Remember_keystore_password_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Remember_keystore_password_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Remember_keystore_password_response_t {
    pub kind: logos_rln_Remember_keystore_password_response_KIND_t,
    pub value: logos_rln_Remember_keystore_password_response_t_value,
}
pub type logos_rln_Select_membership_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Select_membership_response_CASE_Map_failure: logos_rln_Select_membership_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Select_membership_response_CASE_Map_value: logos_rln_Select_membership_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Select_membership_response_t_value {
    pub arm_Map_failure: logos_rln_Select_membership_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Select_membership_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Select_membership_response_t {
    pub kind: logos_rln_Select_membership_response_KIND_t,
    pub value: logos_rln_Select_membership_response_t_value,
}
pub type logos_rln_Unlock_keystore_auto_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Unlock_keystore_auto_response_CASE_Map_failure: logos_rln_Unlock_keystore_auto_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Unlock_keystore_auto_response_CASE_Map_value: logos_rln_Unlock_keystore_auto_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Unlock_keystore_auto_response_t_value {
    pub arm_Map_failure: logos_rln_Unlock_keystore_auto_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Unlock_keystore_auto_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Unlock_keystore_auto_response_t {
    pub kind: logos_rln_Unlock_keystore_auto_response_KIND_t,
    pub value: logos_rln_Unlock_keystore_auto_response_t_value,
}
pub type logos_rln_Unlock_keystore_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Unlock_keystore_response_CASE_Map_failure: logos_rln_Unlock_keystore_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Unlock_keystore_response_CASE_Map_value: logos_rln_Unlock_keystore_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Unlock_keystore_response_t_value {
    pub arm_Map_failure: logos_rln_Unlock_keystore_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Unlock_keystore_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Unlock_keystore_response_t {
    pub kind: logos_rln_Unlock_keystore_response_KIND_t,
    pub value: logos_rln_Unlock_keystore_response_t_value,
}
pub type logos_rln_Validate_proof_response_KIND_t = u32;
pub const LOGOS_ARM_rln_Validate_proof_response_CASE_Map_failure: logos_rln_Validate_proof_response_KIND_t = 0;
pub const LOGOS_ARM_rln_Validate_proof_response_CASE_Map_value: logos_rln_Validate_proof_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_rln_Validate_proof_response_t_value {
    pub arm_Map_failure: logos_rln_Validate_proof_response_AR_Map_failure_t,
    pub arm_Map_value: logos_rln_Validate_proof_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_rln_Validate_proof_response_t {
    pub kind: logos_rln_Validate_proof_response_KIND_t,
    pub value: logos_rln_Validate_proof_response_t_value,
}
pub type logos_rln_Generate_proof_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_rln_Registry_id_t, logos_rln_Rln_identifier_t, logos_tstr_size_0_2097152_t, logos_rln_Timestamp_t, *mut logos_rln_Generate_proof_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Get_epoch_quota_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_rln_Registry_id_t, logos_rln_Rln_identifier_t, logos_rln_Timestamp_t, *mut logos_rln_Get_epoch_quota_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Get_membership_state_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_rln_Registry_id_t, logos_rln_Rln_identifier_t, *mut logos_rln_Get_membership_state_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Get_memberships_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_rln_Registry_id_t, *mut logos_rln_Get_memberships_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Get_merkle_proof_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, i64, logos_rln_Registry_id_t, *mut logos_rln_Get_merkle_proof_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Get_registry_parameters_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_rln_Registry_id_t, logos_rln_Rln_identifier_t, *mut logos_rln_Get_registry_parameters_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Get_valid_roots_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_rln_Registry_id_t, *mut logos_rln_Get_valid_roots_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Lock_keystore_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_rln_Lock_keystore_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Register_membership_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_0_16384_t, logos_rln_Registry_id_t, logos_rln_Rln_identifier_t, *mut logos_rln_Register_membership_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Remember_keystore_password_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_rln_Remember_keystore_password_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Select_membership_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_rln_Registry_id_t, logos_rln_Rln_identifier_t, logos_tstr_size_0_4096_t, *mut logos_rln_Select_membership_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Unlock_keystore_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_0_1024_t, *mut logos_rln_Unlock_keystore_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Unlock_keystore_auto_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_rln_Unlock_keystore_auto_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_rln_Validate_proof_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_0_16384_t, logos_rln_Registry_id_t, logos_rln_Rln_identifier_t, logos_tstr_size_0_2097152_t, logos_rln_Timestamp_t, *mut logos_rln_Validate_proof_response_t) -> sdk__::abi::c::logos_result_t;
}
