//! # CLI::Dispatch::Artifact: the `artifact` verb
//!
//! ## Contract
//!
//! - `Fn(Option<&String>) -> anyhow::Result<()>`: with a config path, realises
//!   the declared candidate set through `Artifact::Place::Fn`; without one,
//!   places the server tree through `Artifact::Server::Fn` with
//!   `Layout::Default::Fn()`.
//! - Refuses a placement failure (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It does not compile anything; it is a placement verb only.

/// Run `artifact`: place the server tree, or the candidate set a config names.
pub fn Fn(Config:Option<&String>) -> anyhow::Result<()> {
	match Config {
		Some(Config) => {
			crate::Artifact::Place::Fn(std::path::Path::new(Config))
		},

		None => crate::Artifact::Server::Fn(&crate::Layout::Default::Fn()),
	}
}
