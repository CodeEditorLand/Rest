//! Rest's own model projection must equal what its derivation renders now.

use std::path::Path;

#[test]
fn the_committed_services_projection_is_current() {
	let ElementDir = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Store = ElementDir.join("../../Target/Knowledge.redb");

	if !Store.is_file() {
		// No store has been written in this checkout; the gate needs one.
		return;
	}

	let Expected = Library::Model::Services(&Store, "working-tree").expect("renders");

	Model::Gate(ElementDir, "Services.md", &Expected).expect("the committed projection is current");

	let Expected = Library::Model::Channels(&Store, "working-tree").expect("renders");

	Model::Gate(ElementDir, "Channels.md", &Expected).expect("the committed projection is current");
}
