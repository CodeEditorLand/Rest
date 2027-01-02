//! # Test::Effective::Support::Editor: the pinned Editor tree, relative to this crate

/// The pinned Editor tree, relative to this crate.
pub fn Fn() -> std::path::PathBuf {
	std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

use LibraryRest::Configuration::Request::Effective;
