//! # Test::FactSnapshot::SidePassCache::Support::Cache::Manager: persistent side-pass cache manager
//!
//! ## Contract
//!
//! - `Fn(Root) -> Hosted::Cache::Manager::Manager`: a persistent cache
//!   manager rooted at `Root/stage-cache`.

/// A persistent cache manager rooted at `Root/stage-cache`.
pub(crate) fn Fn(Root: &Path) -> Hosted::Cache::Manager::Manager {
	Hosted::Cache::Manager::Manager::New(
		Root.join("stage-cache"),
		Hosted::Cache::Policy::CachePolicyRow::Persistent(),
	)
}

use std::path::Path;
