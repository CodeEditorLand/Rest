//! # Test::WatchAtlas: the Watch Atlas nodes match the declared machine
//!
//! ## Contract
//!
//! - `Atlas_Nodes_Match_Machine_Rows`: `AtlasNodes::NODES` MUST carry one
//!   `State` node per `Machine::States()` and one `Transition` node per
//!   `Machine::Rows()` with matching `From`, `Event`, `To` and `Guard`.
//! - `Atlas_Nodes_Are_Connected_To_Source`: the root node's parent MUST be the
//!   `Machine.rs` file node and the root MUST name the Atlas node file.
//!
//! ## Limits
//!
//! - Parses the Atlas node constant; it does not open a store or read the
//!   Atlas.
//! - The transition attributes are strings; equality is by text.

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

#[path = "WatchAtlas/Support.rs"]
pub mod Support;
#[path = "WatchAtlas/AtlasNodesMatchMachineRows.rs"]
pub mod AtlasNodesMatchMachineRows;
#[path = "WatchAtlas/AtlasNodesAreConnectedToSource.rs"]
pub mod AtlasNodesAreConnectedToSource;
