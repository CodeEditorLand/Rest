//! # Test::Exclude: fourteen families, three matcher kinds
//!
//! ## Contract
//!
//! - Suite over `Exclude::Family::Fn`, `Exclude::Path`, `Exclude::Content` and
//!   `Exclude::Pattern::Matches`: fourteen uniquely named families each carry
//!   at least one pattern; telemetry paths and subtrees, the `main.js` entry
//!   name and `ipcRenderer` content are owned; unrelated paths and plain
//!   modules are not; `**`, `*` and literal patterns match on segment
//!   boundaries.
//! - The upstream browser worker extension host modules stay outside every
//!   exclusion family (`WorkerHostStaysShipped`).
//! - `BuiltIn`: every omitted upstream built-in has one typed decision
//!   (directory, decision, capability, reason); the `BuiltIn` exclusion family
//!   is derived from it and the test-only decisions match
//!   `Common::Probe::ExtensionScan::Deny::TestOnlyExtensions`.
//! - `MUST NOT` let `Exclude::Path` answer for a `Kind::Content` family
//!   (mechanism: `ContentFamilyNeedsText` asserts the returned kinds).
//! - `MUST NOT` match a suffix without a segment boundary (mechanism:
//!   `LiteralPatternKeepsItsBoundary`).
//!
//! ## Limits
//!
//! - Asserts the built-in families and representative patterns, not every
//!   pattern of every family.
//! - Uses fixed fixture strings; it does not read the retired exclude tree.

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

#[path = "Exclude/BuiltIn.rs"]
pub mod BuiltIn;
#[path = "Exclude/Content.rs"]
pub mod Content;
#[path = "Exclude/Family.rs"]
pub mod Family;
#[path = "Exclude/Path.rs"]
pub mod Path;
#[path = "Exclude/Pattern.rs"]
pub mod Pattern;
