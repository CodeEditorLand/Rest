use std::path::{Path, PathBuf};

use crate::Support::Fixture::Struct as Fixture;
use crate::Support::Write::Fn as Write;

/// `Map::Fn` removes the sibling map and the source-map comment, returning the
/// number of maps removed.
#[test]
pub fn Fn() {
	let Fixture = Fixture::New("maps");

	let Module = Fixture.At("out/module.js");

	Write(
		&Path::new(&Module),
		"export const A = 1;\n//# sourceMappingURL=module.js.map\n",
	);

	Write(&Path::new(&format!("{}.map", Module)), "{\"version\":3}");

	assert_eq!(
		LibraryRest::Server::Map::Fn(&[PathBuf::from(&Module)])
			.expect("maps dropped"),
		1
	);

	assert!(!Path::new(&format!("{}.map", Module)).exists());

	let Text = std::fs::read_to_string(&Module).expect("module");

	assert!(!Text.contains("sourceMappingURL"));

	assert!(Text.contains("export const A = 1;"));
}
