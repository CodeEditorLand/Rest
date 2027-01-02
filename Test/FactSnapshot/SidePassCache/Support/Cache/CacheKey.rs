//! # Test::FactSnapshot::SidePassCache::Support::Cache::CacheKey: side-pass cache key for a kind and semantic input
//!
//! ## Contract
//!
//! - `Fn(Kind, Input) -> Hosted::Cache::Key::Key`: the side-pass cache key
//!   over `SidePassCache::Namespace`, kind name, generator, semantic input
//!   and configuration digest.

/// The side-pass cache key for a kind and semantic input.
pub(crate) fn Fn(
	Kind: SidePassCache::Kind,

	Input: &str,
) -> Hosted::Cache::Key::Key {
	Hosted::Stage::Cache::Identity::New(
		SidePassCache::Namespace,
		Kind.Name(),
		&Kind.Generator(),
	)
	.With_Input(Input)
	.With_Configuration(&Kind.Configuration_Digest())
	.Key()
	.expect("side-pass cache key")
}

use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;
