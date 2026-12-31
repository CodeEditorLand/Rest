//! # Test::RouteShell: canonical shell table projected with origins
//!
//! ## Contract
//!
//! - `Fact::Upstream::RouteShell::Fn()` projects every canonical
//!   `Common::Domain::RouteShell::Table::Const` row into
//!   `Common::RouteShell::Row::Row` with `Variant`, `Page`, `RouteID`, `Routes`,
//!   `Boot`, `PackName`, `Desktop` and `Origin`
//!   (`Common::Domain::RouteShell::Table::Const#<Variant>`).
//! - `MUST` keep the representative Wind route ids: `Browser -> R1`, `Mountain
//!   -> R3`, `Node -> R33`.
//! - `MUST` carry an origin on every row and name only known routes.
//!
//! ## Limits
//!
//! - Projects the canonical Common tables only; asserts representative rows, not
//!   the full table.
//!
//! Because: the shell table is the one Sky declaration Rest needs, and it lies
//! outside Rest's pinned VS Code source scan.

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

#[path = "RouteShell/UpstreamShellTableIsReflected.rs"]
pub mod UpstreamShellTableIsReflected;
