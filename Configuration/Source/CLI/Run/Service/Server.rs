//! # CLI::Run::Service::Server: the `Server` verb
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: compiles the VS Code server tree
//!   (`Server::Run::Fn::Fn`) and, only when that succeeds, runs `Publish` (the
//!   `Tree` artefact), `Fact` (one OXC pass writing every fact table), `Model`
//!   (the Element's projection), and `Publish` again so the recorded `Tree`
//!   digest is closed over the projected `Model/*.md` files.
//! - `MUST NOT` run the three follow-up steps when the compile failed
//!   (mechanism: `Outcome.is_ok()` match).
//! - Refuses a compile error by returning it (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - A publication failure is a warning inside `Publish`, not a failure of this
//!   verb: the tree exists either way.
//! - The follow-up steps run for their side effects and their errors do not
//!   change the returned compile outcome.
//!
//! Schema index: `Server` declares the verb and its three children: `Publish`,
//! `Fact`, `Model`.

pub mod Fact;

pub mod Model;

pub mod Publish;

/// Run `server`: compile the tree, publish the artefact, derive the facts,
/// refresh the projection.
pub async fn Fn() -> anyhow::Result<()> {

	let Outcome = crate::Server::Run::Fn::Fn().await;

	if Outcome.is_ok() {
		let Store = super::Store::Path();

		Publish::Fn(&Store);

		Fact::Fn(&Store);

		Model::Fn(&Store);

		// Close the published Tree digest over the projected Model files; the
		// earlier Publish ran before Model wrote them, so the record would be
		// stale for consumers that require Rest/Tree to be closed.
		Publish::Fn(&Store);
	}

	Outcome
}
