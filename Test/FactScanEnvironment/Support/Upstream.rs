//! # Test::FactScanEnvironment::Support::Upstream: the pinned VS Code TypeScript source root

/// The pinned VS Code TypeScript source root.
pub fn Fn() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src")
}

use std::path::PathBuf;
