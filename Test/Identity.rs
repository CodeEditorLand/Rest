//! # Test::Identity: handles are deterministic, space-local and four bytes
//!
//! ## Contract
//!
//! - Suite over `Identity::Snapshot`: two snapshots minted from the same name
//!   sequence compare handle by handle, the same name returns the same handle,
//!   `Module.Name(handle)` round-trips, and each ID type is four bytes.
//! - `MUST` mint the module and resource spaces from separate sequences: the
//!   same name gets the same index in both and the handles are distinct types
//!   (mechanism: `ModuleID`/`ResourceID` newtypes).
//! - `MUST` resolve an index beyond a space's length to `None` (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - Does not test `OperationID` or `SymbolID` minting, only their size.
//! - Does not exercise a cross-space lookup: the two handle types do not unify,
//!   so only `Space::Name` with a raw index is tested.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Identity/MintingIsDeterministic.rs"]
pub mod MintingIsDeterministic;
#[path = "Identity/TheSameNameIsTheSameHandle.rs"]
pub mod TheSameNameIsTheSameHandle;
#[path = "Identity/NameRoundTrips.rs"]
pub mod NameRoundTrips;
#[path = "Identity/SpacesAreSeparateSequences.rs"]
pub mod SpacesAreSeparateSequences;
#[path = "Identity/AHandleIsFourBytes.rs"]
pub mod AHandleIsFourBytes;
