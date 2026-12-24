//! # Test::Apply: selection precedes reading, refusal is a record
//!
//! ## Contract
//!
//! - Suite over `Apply::Fn(<Root>, <Selected>) -> Report`: an owned module is
//!   replaced by its re-export, a second run writes nothing, an unrelated
//!   module is untouched, a binary artifact is not read as a module, and an
//!   ambiguous or unmaterialisable contract is refused with its reason.
//! - `MUST NOT` share a fixture directory: each test owns and clears
//!   `CARGO_TARGET_TMPDIR/Apply/<Name>` (mechanism: `Root`).
//! - `MUST NOT` assert on the report alone: every outcome reads the bytes on
//!   disk back (mechanism: `std::fs::read_to_string`).
//!
//! ## Limits
//!
//! - Tests only the `ElectronIPCMainProcessService` contract and the two
//!   refusal paths it constructs; other contracts are not exercised here.
//! - Does not test the full compiler pipeline; `Compile` owns the end-to-end
//!   probes.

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

#[path = "Apply/Support.rs"]
pub mod Support;
#[path = "Apply/OwnedModuleIsRewritten.rs"]
pub mod OwnedModuleIsRewritten;
#[path = "Apply/BinaryArtifactIsNotReadAsAModule.rs"]
pub mod BinaryArtifactIsNotReadAsAModule;
#[path = "Apply/SecondRunWritesNothing.rs"]
pub mod SecondRunWritesNothing;
#[path = "Apply/UnrelatedModuleIsLeftAlone.rs"]
pub mod UnrelatedModuleIsLeftAlone;
#[path = "Apply/AmbiguousContractIsRefused.rs"]
pub mod AmbiguousContractIsRefused;
#[path = "Apply/UnmaterialisableContractIsRefused.rs"]
pub mod UnmaterialisableContractIsRefused;
