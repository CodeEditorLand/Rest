//! # Test::TauriConfig: Mountain's Tauri config reflected with origins
//!
//! ## Contract
//!
//! - `Fact::Upstream::TauriConfig::Fn(<tauri.conf.json>)` reflects every config
//!   entry into `Common::TauriConfig::Row` with `Key`, `Value`, `Kind` and
//!   `Origin` (`Element/Mountain/tauri.conf.json#<Key>`).
//! - `MUST` reflect `identifier`, `productName` and the bundle entries (e.g.
//!   `bundle.icon`, `bundle.externalBin[0]`), including container rows.
//! - `MUST` carry an origin on every row naming the Mountain config file and
//!   the row's dotted key path.
//! - `MUST` publish the rows into the typed `Store::Upstream::TauriConfig` redb
//!   table.
//!
//! ## Limits
//!
//! - Reads the authored Mountain config only; asserts representative rows, not
//!   the full table.
//!
//! Because: the Tauri configuration is Mountain's declaration, and it lies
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

#[path = "TauriConfig/UpstreamTauriConfigIsReflected.rs"]
pub mod UpstreamTauriConfigIsReflected;
#[path = "TauriConfig/TauriConfigTableIsWritten.rs"]
pub mod TauriConfigTableIsWritten;
