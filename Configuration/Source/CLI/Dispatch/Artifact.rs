//! # CLI::Dispatch::Artifact: the `artifact` verb
//!
//! ## What this is
//!
//! A placement, not a compilation: with `--config` it realises a declared
//! candidate set from a JSON config; without one it places the server tree.
//!
//! ## Why it exists
//!
//! The placements are a mutation in this crate, so the build does not
//! serialise a list only to parse it back - the server tree is the default,
//! and a config is still honoured for an ad-hoc placement.
//!
//! ## What it refuses
//!
//! - A second placement list: the server placements are `Artifact::Server`, the
//!   ad-hoc ones come from the named config file.

/// Run `artifact`: place the server tree, or the candidate set a config names.
pub fn Fn(Config:Option<&String>) -> anyhow::Result<()> {
	match Config {
		Some(Config) => {
			crate::Artifact::Place::Fn(std::path::Path::new(Config))
		},

		None => crate::Artifact::Server::Fn(&crate::Layout::Default::Fn()),
	}
}
