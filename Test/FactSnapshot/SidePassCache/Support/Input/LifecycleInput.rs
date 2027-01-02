//! # Test::FactSnapshot::SidePassCache::Support::Input::LifecycleInput: lifecycle phase semantic input path
//!
//! ## Contract
//!
//! - `Fn(Root) -> PathBuf`: the lifecycle phase semantic input path under the
//!   pinned Editor source tree.

/// The lifecycle phase semantic input path under the pinned Editor source tree.
pub(crate) fn Fn(Root: &Path) -> PathBuf {
	Root.join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/lifecycle/common/lifecycle.ts",
	)
}

use std::path::{Path, PathBuf};
