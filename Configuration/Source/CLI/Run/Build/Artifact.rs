//! # CLI::Run::Build::Artifact: the `Artifact` verb
//!
//! ## Contract
//!
//! - `Fn(Option<&str>) -> anyhow::Result<()>`: with a `--Config` path, realises
//!   the declared candidate set through `Artifact::Place::Fn`; without one,
//!   places the server tree through `Artifact::Server::Fn::Fn` with
//!   `Layout::Default::Fn::Fn()`.
//! - Refuses a placement failure (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It does not compile anything; it is a placement verb only.

/// Run `Artifact`: place the server tree, or the candidate set a config names.
pub fn Fn(Config:Option<&str>) -> anyhow::Result<()> {

	match Config {
		Some(Config) => {
			crate::Artifact::Place::Fn(std::path::Path::new(Config))
		},

		None => {
			crate::Artifact::Server::Fn::Fn(&crate::Layout::Default::Fn::Fn())
		},
	}
}
