//! # Test::WatchAtlas: the Watch manifest matches the declared machine
//!
//! ## Contract
//!
//! - `Manifest_Matches_Machine_Rows`: `AtlasManifest::NODES` MUST carry one
//!   `State` node per `Machine::States()` and one `Transition` node per
//!   `Machine::Rows()` with matching `From`, `Event`, `To` and `Guard`.
//! - `Manifest_Is_Connected_To_Source`: the root node's parent MUST be the
//!   `Machine.rs` file node and the root MUST name the manifest file.
//!
//! ## Limits
//!
//! - Parses the manifest constant; it does not open a store or read the Atlas.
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

use std::collections::BTreeSet;

use Composite::Atlas::{Atlas, Node};
use LibraryRest::CLI::Run::Watch::{AtlasManifest, Machine};

/// One attribute value by key.
fn Attribute(Node:&Node, Key:&str) -> String {
	Node.Attributes
		.iter()
		.find(|(Each, _)| Each == Key)
		.map(|(_, Value)| Value.clone())
		.unwrap_or_default()
}

#[test]
fn Manifest_Matches_Machine_Rows() {
	let Nodes =
		Atlas::Parse_Nodes(AtlasManifest::NODES, None).expect("manifest nodes");

	let States:BTreeSet<String> = Nodes
		.iter()
		.filter(|Each| Each.Kind == "State")
		.map(|Each| Each.ID.rsplit('.').next().unwrap_or("").to_string())
		.collect();

	let Expected_States:BTreeSet<String> =
		Machine::States().into_iter().collect();

	assert_eq!(
		States, Expected_States,
		"manifest states match Machine::States"
	);

	let Transitions:Vec<&Node> =
		Nodes.iter().filter(|Each| Each.Kind == "Transition").collect();

	let Rows = Machine::Rows();

	assert_eq!(
		Transitions.len(),
		Rows.len(),
		"manifest transitions match rows"
	);

	for Row in &Rows {
		let Found = Transitions.iter().any(|Each| {
			Attribute(Each, "From") == Row.From
				&& Attribute(Each, "Event") == Row.Event
				&& Attribute(Each, "To") == Row.To
				&& Attribute(Each, "Guard") == Row.Guard
		});

		assert!(
			Found,
			"manifest carries {}:{}:{} -> {}",
			Row.Machine, Row.From, Row.Event, Row.To
		);
	}
}

#[test]
fn Manifest_Is_Connected_To_Source() {
	let Nodes =
		Atlas::Parse_Nodes(AtlasManifest::NODES, None).expect("manifest nodes");

	let Root = Nodes
		.iter()
		.find(|Each| Each.ID == "Rest.Watch")
		.expect("manifest root");

	assert_eq!(
		Root.Parent.as_deref(),
		Some("Land/Element/Rest/Configuration/Source/CLI/Run/Watch/Machine.rs")
	);

	assert_eq!(
		Attribute(Root, "manifest"),
		"Land/Element/Rest/Configuration/Source/CLI/Run/Watch/AtlasManifest.rs"
	);
}
