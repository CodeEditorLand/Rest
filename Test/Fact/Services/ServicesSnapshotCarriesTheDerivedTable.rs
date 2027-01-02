//! # Test::Fact::Services::ServicesSnapshotCarriesTheDerivedTable: the derived Service table carries the expected membership

/// The derived Service table carries the expected membership.
#[test]
pub fn Fn() {
	let Store = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../Target/Knowledge.redb");

	if !Store.is_file() {
		// No store has been written in this checkout; the gate needs one.
		return;
	}

	let Snapshot = Store::Foundation::Snapshot::Load::Fn(&Store)
		.expect("the snapshot loads");

	let IDs: Vec<&str> =
		Snapshot.Services.iter().map(|Each| Each.ID.as_str()).collect();

	assert!(IDs.len() > 700, "expected the derived table, got {}", IDs.len());

	assert!(
		IDs.contains(&"fileService"),
		"fileService is a declared VSCode service"
	);

	assert!(
		IDs.contains(&"telemetryService"),
		"telemetryService is a declared VSCode service"
	);

	assert!(!IDs.contains(&"notARealService"), "an undeclared id is not known");
}

use std::path::Path;
