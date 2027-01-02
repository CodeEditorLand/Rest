//! # Test::FactSnapshot::SidePassCache::Support::Input::InputsWith: input digests with one kind overridden
//!
//! ## Contract
//!
//! - `Fn(Root, Kind, Input) -> Vec<(SidePassCache::Kind, String)>`: all
//!   semantic input digests with the named kind's digest replaced by `Input`.

/// All semantic input digests with the named kind's digest replaced by `Input`.
pub(crate) fn Fn(
	Root: &Path,

	Kind: SidePassCache::Kind,

	Input: String,
) -> Vec<(SidePassCache::Kind, String)> {
	All_Inputs(Root)
		.into_iter()
		.map(
			|(Each, Value)| {
				if Each == Kind { (Each, Input.clone()) } else { (Each, Value) }
			},
		)
		.collect()
}

use std::path::Path;

use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::Input::AllInputs::Fn as All_Inputs;
