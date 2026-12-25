//! # Test::Effective: the upstream value, and the origin of the one in force
//!
//! ## Contract
//!
//! - Suite over `Configuration::Request::Effective::Fn(<Editor>)` and
//!   `Resolve`: the pinned `tsconfig` declares `ES2024`, `nodenext`,
//!   `useDefineForClassFields: false`, `sourceMap: false` and `removeComments:
//!   false`; an explicit `ESNext` is recorded as `Origin::Override`, inheriting
//!   upstream is `Origin::Inherited`, and `Compiler::Struct::From` inherits the
//!   pinned profile while the standalone default remains `esnext`.
//! - Refuses a missing tree as an empty configuration: `Fn` returns `None`
//!   (mechanism: `Option`).
//! - `MUST NOT` guess a setting the file does not declare from a default.
//!
//! ## Limits
//!
//! - Depends on the pinned Editor tree at
//!   `../../Dependency/Microsoft/Dependency/Editor` and asserts its current
//!   values; an upstream change fails the suite.
//! - Covers only the fields asserted here, not the whole `tsconfig` surface.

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

#[path = "Effective/Support.rs"]
pub mod Support;
#[path = "Effective/PinnedUpstreamDeclaresES2024.rs"]
pub mod PinnedUpstreamDeclaresES2024;
#[path = "Effective/RestDefaultIsRecordedAsAnOverride.rs"]
pub mod RestDefaultIsRecordedAsAnOverride;
#[path = "Effective/InheritingTheUpstreamValueIsNotAnOverride.rs"]
pub mod InheritingTheUpstreamValueIsNotAnOverride;
#[path = "Effective/AbsentTreeIsNotAnEmptyConfiguration.rs"]
pub mod AbsentTreeIsNotAnEmptyConfiguration;
#[path = "Effective/CompilerOptionsInheritThePinnedProfile.rs"]
pub mod CompilerOptionsInheritThePinnedProfile;
#[path = "Effective/StandaloneDefaultIsUnchanged.rs"]
pub mod StandaloneDefaultIsUnchanged;
