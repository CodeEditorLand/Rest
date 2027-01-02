//! # Test::FactSnapshot::SidePassCache::Support::Input: lifecycle input path and semantic input digest helpers
//!
//! ## Contract
//!
//! - `AllInputs`: every side-pass kind paired with its semantic input digest
//!   at `Root`.
//! - `InputsWith`: all semantic input digests with the named kind's digest
//!   replaced by `Input`.
//! - `LifecycleInput`: the lifecycle phase semantic input path under the
//!   pinned Editor source tree.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Input/AllInputs.rs"]
pub mod AllInputs;

#[path = "Input/InputsWith.rs"]
pub mod InputsWith;

#[path = "Input/LifecycleInput.rs"]
pub mod LifecycleInput;
