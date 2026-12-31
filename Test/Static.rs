//! # Test::Static: every declared `FactKind` matches its fixture
//!
//! ## Contract
//!
//! - Suite over `Fact::Analysis::Kinds::Defaults` and
//!   `Fact::Analysis::Match::Entry::From`: the ten declared kinds carry an id,
//!   a node, a callee and `Claimed`, each kind matches its fixture, and every
//!   hit has a non-empty key and a positive line.
//! - `MUST` make `Commands`, `Services`, `Keybindings` and `Menus` each match
//!   exactly one fixture with the expected key (mechanism: `assert_eq!`).
//! - `MUST` leave an unknown callee unmatched (mechanism: `Hits.is_empty()`).
//!
//! ## Limits
//!
//! - One synthetic TypeScript source covers all ten kinds; no upstream file is
//!   scanned.
//! - Asserts the four keys named above, not the keys of `Channels`,
//!   `ChannelUse`, `RemoteServiceMain`, `RemoteServiceShared`, `Proxies` or
//!   `ExtensionPoints`.
//! - Accessor source-text checks were pruned: accessor service exposure is a
//!   typed descriptor contract (task-221), not a text scan of a TS source.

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

#[path = "Static/EveryDeclaredKindMatchesItsFixture.rs"]
pub mod EveryDeclaredKindMatchesItsFixture;
#[path = "Static/AnUnknownKindIsInert.rs"]
pub mod AnUnknownKindIsInert;
