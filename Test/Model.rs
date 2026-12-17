//! # Rest::Test::Model: Rest's model projections equal the derivation
//!
//! ## What this is
//!
//! Renders `Library::Model::Plan::Services` from `Target/Knowledge.redb` and
//! runs `Store::Model::Gate` against the committed `Services.md`; skipped when
//! no store exists.
//!
//! ## What it refuses
//!
//! - A stale committed projection: the gate fails the test.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::Path;

#[test]
fn the_committed_services_projection_is_current() {
	let ElementDir = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Store = ElementDir.join("../../Target/Knowledge.redb");

	if !Store.is_file() {
		// No store has been written in this checkout; the gate needs one.
		return;
	}

	let Services = Library::Model::Plan::Services(&Store, "working-tree")
		.expect("renders");

	Store::Model::Gate(ElementDir, "Services.md", &Services)
		.expect("the committed projection is current");

	let Channels = Library::Model::Plan::Channels(&Store, "working-tree")
		.expect("renders");

	Store::Model::Gate(ElementDir, "Channels.md", &Channels)
		.expect("the committed projection is current");

	let Schemas =
		Library::Model::Plan::Schemas(&Store, "working-tree").expect("renders");

	Store::Model::Gate(ElementDir, "Schemas.md", &Schemas)
		.expect("the committed projection is current");

	let Proxies =
		Library::Model::Plan::Proxies(&Store, "working-tree").expect("renders");

	Store::Model::Gate(ElementDir, "Proxies.md", &Proxies)
		.expect("the committed projection is current");

	let Conditions = Library::Model::Plan::Conditions(&Store, "working-tree")
		.expect("renders");

	Store::Model::Gate(ElementDir, "Conditions.md", &Conditions)
		.expect("the committed projection is current");

	let Commands = Library::Model::Plan::Commands(&Store, "working-tree")
		.expect("renders");

	Store::Model::Gate(ElementDir, "Commands.md", &Commands)
		.expect("the committed projection is current");

	// The requirements the plans generated for those projections, re-derived.
	let Requirements = vec![
		Store::Model::Check(
			"Rest",
			"Services",
			"Services.md",
			ElementDir,
			"working-tree",
			&Services,
		),
		Store::Model::Check(
			"Rest",
			"Channels",
			"Channels.md",
			ElementDir,
			"working-tree",
			&Channels,
		),
		Store::Model::Check(
			"Rest",
			"Schemas",
			"Schemas.md",
			ElementDir,
			"working-tree",
			&Schemas,
		),
		Store::Model::Check(
			"Rest",
			"Proxies",
			"Proxies.md",
			ElementDir,
			"working-tree",
			&Proxies,
		),
		Store::Model::Check(
			"Rest",
			"Conditions",
			"Conditions.md",
			ElementDir,
			"working-tree",
			&Conditions,
		),
		Store::Model::Check(
			"Rest",
			"Commands",
			"Commands.md",
			ElementDir,
			"working-tree",
			&Commands,
		),
	];

	for Each in &Requirements {
		assert_eq!(
			Each.Status, "Satisfied",
			"requirement {} is {}",
			Each.Id, Each.Status
		);
	}

	let Requirements_Text =
		Store::Model::Requirements("Rest", "working-tree", &Requirements);

	Store::Model::Gate(ElementDir, "Requirements.md", &Requirements_Text)
		.expect("the committed requirements projection is current");

	let Output = format!(
		"Services.md={};Channels.md={};Schemas.md={};Proxies.md={};Conditions.\
		 md={};Commands.md={};Requirements.md={}",
		Store::Model::Digest_Of(&Services),
		Store::Model::Digest_Of(&Channels),
		Store::Model::Digest_Of(&Schemas),
		Store::Model::Digest_Of(&Proxies),
		Store::Model::Digest_Of(&Conditions),
		Store::Model::Digest_Of(&Commands),
		Store::Model::Digest_Of(&Requirements_Text),
	);

	let Run = Library::Model::Receipt::Fn("working-tree", &Output);

	Store::Model::Gate(
		ElementDir,
		"Receipts.md",
		&Store::Model::Receipts("Rest", "working-tree", &[Run]),
	)
	.expect("the committed receipts projection is current");
}
