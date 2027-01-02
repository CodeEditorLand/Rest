//! # Test::FactSnapshot::SidePassCache::Support::Cache::PruneManager: persistent prune cache manager with zero temp grace
//!
//! ## Contract
//!
//! - `Fn(Root) -> Hosted::Cache::Manager::Manager`: a persistent manager rooted
//!   at `Root/stage-cache` with zero temp grace.

/// A persistent manager rooted at `Root/stage-cache` with zero temp grace.
pub(crate) fn Fn(Root: &Path) -> Hosted::Cache::Manager::Manager {
	Hosted::Cache::Manager::Manager::New(
		Root.join("stage-cache"),
		Hosted::Cache::Policy::CachePolicyRow::Persistent().With_Limits(
			Hosted::Cache::Limits::Limits {
				Temp_Grace: std::time::Duration::ZERO,
				..Default::default()
			},
		),
	)
}

use std::path::Path;
