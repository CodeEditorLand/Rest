//! # Test::Model: Rest's model projections equal the derivation
//!
//! ## Contract
//!
//! - Suite over `LibraryRest::Model::Plan` and
//!   `LibraryRest::Model::Receipt::Fn`: renders the `Services`, `Channels`,
//!   `Schemas`, `Proxies`, `Conditions`, `Commands`, `Extensions`,
//!   `Workarounds` and `Requirement` projections from `Target/Knowledge.redb`
//!   and gates each against its committed `Model/<Name>.md`.
//! - `MUST` leave every declared workaround's `Cause` resolved, keep no open
//!   workaround whose cause is closed, and make the workaround census agree
//!   with the rows (mechanism: `Store::Workaround` checks).
//! - `MUST` satisfy every `Store::Model::Check` requirement for the eight
//!   projections (mechanism: `assert_eq!` on `Status`).
//!
//! ## Limits
//!
//! - Returns early without asserting when `Target/Knowledge.redb` is absent.
//! - Rewrites `Model/*.md` only when `LAND_MODEL_WRITE` is set; the gate is the
//!   assertion.
//! - Reads the store as `"working-tree"`; no other revision is checked.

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

use std::path::Path;

/// Gate a committed projection against its rendering, or write it first when
/// `LAND_MODEL_WRITE` is set in the environment (the regeneration switch).
fn Projected(ElementDir:&Path, File:&str, Text:&str) {
	if std::env::var("LAND_MODEL_WRITE").is_ok() {
		std::fs::write(&ElementDir.join("Model").join(File), Text)
			.expect("writes the projection");
	}

	Projective::File::Gate(ElementDir, File, Text)
		.expect("the committed projection is current");
}

/// Every committed projection is current, the workaround tables agree with
/// the census, and every requirement is satisfied.
#[test]
fn the_committed_services_projection_is_current() {
	let ElementDir = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Store = ElementDir.join("../../Target/Knowledge.redb");

	if !Store.is_file() {
		// No store has been written in this checkout; the gate needs one.
		return;
	}

	let Services = LibraryRest::Model::Plan::Services(&Store, "working-tree")
		.expect("renders");

	Projected(ElementDir, "Services.md", &Services);

	let Channels = LibraryRest::Model::Plan::Channels(&Store, "working-tree")
		.expect("renders");

	Projected(ElementDir, "Channels.md", &Channels);

	let Schemas = LibraryRest::Model::Plan::Schemas(&Store, "working-tree")
		.expect("renders");

	Projected(ElementDir, "Schemas.md", &Schemas);

	let Proxies = LibraryRest::Model::Plan::Proxies(&Store, "working-tree")
		.expect("renders");

	Projected(ElementDir, "Proxies.md", &Proxies);

	let Conditions =
		LibraryRest::Model::Plan::Conditions(&Store, "working-tree")
			.expect("renders");

	Projected(ElementDir, "Conditions.md", &Conditions);

	let Commands = LibraryRest::Model::Plan::Commands(&Store, "working-tree")
		.expect("renders");

	Projected(ElementDir, "Commands.md", &Commands);

	let Extensions =
		LibraryRest::Model::Plan::Extensions(&Store, "working-tree")
			.expect("renders");

	Projected(ElementDir, "Extensions.md", &Extensions);

	let Workarounds =
		LibraryRest::Model::Plan::Workarounds(&Store, "working-tree")
			.expect("renders");

	Projected(ElementDir, "Workarounds.md", &Workarounds);

	// Every declared workaround's Cause resolves to a declared row.
	let Unresolved = Store::Workaround::Unresolved(&Store).expect("resolves");

	assert!(
		Unresolved.is_empty(),
		"unresolved workaround causes: {}",
		Unresolved.join("; ")
	);

	// A closed cause must not keep an open workaround row.
	let Stale = Store::Workaround::Stale(&Store).expect("stale check runs");

	assert!(
		Stale.is_empty(),
		"stale workarounds (closed cause still open): {}",
		Stale.join("; ")
	);

	// The census agrees with the rows Rest projects.
	let Rest_Rows = Store::Workaround::Read(&Store)
		.expect("reads")
		.into_iter()
		.filter(|Each| Each.Element == "Rest")
		.count();

	let Census = Store::Workaround::Census(&Store).expect("census runs");

	let Rest_Census = Census
		.iter()
		.find(|(Element, _)| Element == "Rest")
		.map(|(_, Count)| *Count)
		.unwrap_or(0);

	assert_eq!(
		Rest_Census, Rest_Rows,
		"workaround census for Rest is {Rest_Census}, rows are {Rest_Rows}"
	);

	// The requirements the plans generated for those projections, re-derived.
	let Requirement = vec![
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
		Store::Model::Check(
			"Rest",
			"Extensions",
			"Extensions.md",
			ElementDir,
			"working-tree",
			&Extensions,
		),
		Store::Model::Check(
			"Rest",
			"Workarounds",
			"Workarounds.md",
			ElementDir,
			"working-tree",
			&Workarounds,
		),
	];

	for Each in &Requirement {
		assert_eq!(
			Each.Status, "Satisfied",
			"requirement {} is {}",
			Each.ID, Each.Status
		);
	}

	let Requirement_Text =
		Store::Model::Requirement("Rest", "working-tree", &Requirement);

	Projected(ElementDir, "Requirement.md", &Requirement_Text);

	Projected(
		ElementDir,
		"Receipts.md",
		&Store::Model::Receipts(
			"Rest",
			"working-tree",
			&[LibraryRest::Model::Receipt::Fn(
				"working-tree",
				&format!(
					"Services.md={};Channels.md={};Schemas.md={};Proxies.\
					 md={};Conditions.md={};Commands.md={};Extensions.md={};\
					 Workarounds.md={};Requirement.md={}",
					Projective::File::Digest_Of(&Services),
					Projective::File::Digest_Of(&Channels),
					Projective::File::Digest_Of(&Schemas),
					Projective::File::Digest_Of(&Proxies),
					Projective::File::Digest_Of(&Conditions),
					Projective::File::Digest_Of(&Commands),
					Projective::File::Digest_Of(&Extensions),
					Projective::File::Digest_Of(&Workarounds),
					Projective::File::Digest_Of(&Requirement_Text),
				),
			)],
		),
	);
}
