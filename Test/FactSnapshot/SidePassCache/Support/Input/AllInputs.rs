//! # Test::FactSnapshot::SidePassCache::Support::Input::AllInputs: all side-pass input digests
//!
//! ## Contract
//!
//! - `Fn(Root) -> Vec<(SidePassCache::Kind, String)>`: every side-pass kind
//!   paired with its semantic input digest at `Root`.

/// Every side-pass kind paired with its semantic input digest at `Root`.
pub(crate) fn Fn(Root: &Path) -> Vec<(SidePassCache::Kind, String)> {
	SidePassCache::Kind::All()
		.into_iter()
		.map(|Kind| (Kind, Kind.Input_Digest(Root)))
		.collect()
}

use std::path::Path;

use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;
