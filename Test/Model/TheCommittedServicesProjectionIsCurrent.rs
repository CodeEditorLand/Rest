//! # Test::Model::TheCommittedServicesProjectionIsCurrent: every committed projection is current, the workaround tables agree with the census, and every requirement is satisfied

/// Every committed projection is current, the workaround tables agree with
/// the census, and every requirement is satisfied.
#[test]
pub fn Fn() {
	let ElementDir = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Store = ElementDir.join("../../Target/Knowledge.redb");

	if !Store.is_file() {
		// No store has been written in this checkout; the gate needs one.
		return;
	}

	let Services = LibraryRest::Model::Plan::Projection::Services::Fn(
		&Store,
		"working-tree",
	)
	.expect("renders");

	Projected(ElementDir, "Services.md", &Services);

	let Channels = LibraryRest::Model::Plan::Projection::Channels::Fn(
		&Store,
		"working-tree",
	)
	.expect("renders");

	Projected(ElementDir, "Channels.md", &Channels);

	let Schemas = LibraryRest::Model::Plan::Projection::Schemas::Fn(
		&Store,
		"working-tree",
	)
	.expect("renders");

	Projected(ElementDir, "Schemas.md", &Schemas);

	let Proxies = LibraryRest::Model::Plan::Projection::Proxies::Fn(
		&Store,
		"working-tree",
	)
	.expect("renders");

	Projected(ElementDir, "Proxies.md", &Proxies);

	let Conditions = LibraryRest::Model::Plan::Projection::Conditions::Fn(
		&Store,
		"working-tree",
	)
	.expect("renders");

	Projected(ElementDir, "Conditions.md", &Conditions);

	let Commands = LibraryRest::Model::Plan::Projection::Commands::Fn(
		&Store,
		"working-tree",
	)
	.expect("renders");

	Projected(ElementDir, "Commands.md", &Commands);

	let Extensions = LibraryRest::Model::Plan::Projection::Extensions::Fn(
		&Store,
		"working-tree",
	)
	.expect("renders");

	Projected(ElementDir, "Extensions.md", &Extensions);

	let Workarounds = LibraryRest::Model::Plan::Projection::Workarounds::Fn(
		&Store,
		"working-tree",
	)
	.expect("renders");

	Projected(ElementDir, "Workarounds.md", &Workarounds);

	// Every declared workaround's Cause resolves to a declared row.
	let Unresolved =
		Store::Workflow::Workaround::Unresolved::Fn(&Store).expect("resolves");

	assert!(
		Unresolved.is_empty(),
		"unresolved workaround causes: {}",
		Unresolved.join("; ")
	);

	// A closed cause must not keep an open workaround row.
	let Stale = Store::Workflow::Workaround::Stale::Fn(&Store)
		.expect("stale check runs");

	assert!(
		Stale.is_empty(),
		"stale workarounds (closed cause still open): {}",
		Stale.join("; ")
	);

	// The census agrees with the rows Rest projects.
	let Rest_Rows = Store::Workflow::Workaround::Read(&Store)
		.expect("reads")
		.into_iter()
		.filter(|Each| Each.Element == "Rest")
		.count();

	let Census =
		Store::Workflow::Workaround::Census::Fn(&Store).expect("census runs");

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
		Store::Build::Model::Check::Fn(
			"Rest",
			"Services",
			"Services.md",
			ElementDir,
			"working-tree",
			&Services,
		),
		Store::Build::Model::Check::Fn(
			"Rest",
			"Channels",
			"Channels.md",
			ElementDir,
			"working-tree",
			&Channels,
		),
		Store::Build::Model::Check::Fn(
			"Rest",
			"Schemas",
			"Schemas.md",
			ElementDir,
			"working-tree",
			&Schemas,
		),
		Store::Build::Model::Check::Fn(
			"Rest",
			"Proxies",
			"Proxies.md",
			ElementDir,
			"working-tree",
			&Proxies,
		),
		Store::Build::Model::Check::Fn(
			"Rest",
			"Conditions",
			"Conditions.md",
			ElementDir,
			"working-tree",
			&Conditions,
		),
		Store::Build::Model::Check::Fn(
			"Rest",
			"Commands",
			"Commands.md",
			ElementDir,
			"working-tree",
			&Commands,
		),
		Store::Build::Model::Check::Fn(
			"Rest",
			"Extensions",
			"Extensions.md",
			ElementDir,
			"working-tree",
			&Extensions,
		),
		Store::Build::Model::Check::Fn(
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

	let Requirement_Text = Store::Build::Model::Requirement::Fn(
		"Rest",
		"working-tree",
		&Requirement,
	);

	Projected(ElementDir, "Requirement.md", &Requirement_Text);

	Projected(
		ElementDir,
		"Receipts.md",
		&Store::Build::Model::Receipts::Fn(
			"Rest",
			"working-tree",
			&[LibraryRest::Model::Receipt::Fn(
				"working-tree",
				&format!(
					"Services.md={};Channels.md={};Schemas.md={};Proxies.\
					 md={};Conditions.md={};Commands.md={};Extensions.md={};\
					 Workarounds.md={};Requirement.md={}",
					Projective::File::Digest_Of::Fn(&Services),
					Projective::File::Digest_Of::Fn(&Channels),
					Projective::File::Digest_Of::Fn(&Schemas),
					Projective::File::Digest_Of::Fn(&Proxies),
					Projective::File::Digest_Of::Fn(&Conditions),
					Projective::File::Digest_Of::Fn(&Commands),
					Projective::File::Digest_Of::Fn(&Extensions),
					Projective::File::Digest_Of::Fn(&Workarounds),
					Projective::File::Digest_Of::Fn(&Requirement_Text),
				),
			)],
		),
	);
}

use std::path::Path;

use crate::Support::Projected::Fn as Projected;
