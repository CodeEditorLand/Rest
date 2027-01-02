//! # Test::SubstituteInfer::Verify: substitute-infer verify tests: absent defaults/exports, matching contracts and opaque providers

#[path = "Verify/AbsentDefaultIsRefused.rs"]
pub mod AbsentDefaultIsRefused;

#[path = "Verify/AbsentOriginalExportIsRefused.rs"]
pub mod AbsentOriginalExportIsRefused;

#[path = "Verify/AbsentProviderExportIsRefused.rs"]
pub mod AbsentProviderExportIsRefused;

#[path = "Verify/MatchingContractVerifies.rs"]
pub mod MatchingContractVerifies;

#[path = "Verify/OpaqueProviderDoesNotForwardDefault.rs"]
pub mod OpaqueProviderDoesNotForwardDefault;

#[path = "Verify/OpaqueProviderLeavesTheNameUnresolved.rs"]
pub mod OpaqueProviderLeavesTheNameUnresolved;
