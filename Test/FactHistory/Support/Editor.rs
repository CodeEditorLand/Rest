//! # Test::FactHistory::Support::Editor: the pinned Editor checkout

/// The pinned Editor checkout.
pub fn Fn() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

use std::path::PathBuf;
