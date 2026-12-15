//! Rest's own model projections must equal what its derivation renders now.

use std::path::Path;

#[test]
fn the_committed_services_projection_is_current() {
	let ElementDir = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Store = ElementDir.join("../../Target/Knowledge.redb");

	if !Store.is_file() {
		// No store has been written in this checkout; the gate needs one.
		return;
	}

	let Services = Library::Model::Services(&Store, "working-tree").expect("renders");

	Store::Model::Gate(ElementDir, "Services.md", &Services).expect("the committed projection is current");

	let Channels = Library::Model::Channels(&Store, "working-tree").expect("renders");

	Store::Model::Gate(ElementDir, "Channels.md", &Channels).expect("the committed projection is current");

	// The requirements the plans generated for those projections, re-derived.
	let Requirements = vec![
		Store::Model::Check("Rest", "Services", "Services.md", ElementDir, "working-tree", &Services),
		Store::Model::Check("Rest", "Channels", "Channels.md", ElementDir, "working-tree", &Channels),
	];

	for Each in &Requirements {
		assert_eq!(Each.Status, "Satisfied", "requirement {} is {}", Each.Id, Each.Status);
	}

	Store::Model::Gate(
		ElementDir,
		"Requirements.md",
		&Store::Model::Requirements("Rest", "working-tree", &Requirements),
	)
	.expect("the committed requirements projection is current");
}
