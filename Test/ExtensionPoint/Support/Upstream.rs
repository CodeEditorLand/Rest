/// The vendored upstream repository this crate compiles.
pub fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;

use LibraryRest::Prerequisite::ExtensionPoint;
