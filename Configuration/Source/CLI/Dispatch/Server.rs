//! # CLI::Dispatch::Server: the `server` verb
//!
//! ## What this is
//!
//! Compiles the VS Code server tree (`Server::Fn`), then runs the three steps
//! that make the build usable by the other Elements: `Publish` (the `Tree`
//! artefact and the `Notice` derivation), `Facts` (one OXC pass writing every
//! fact table) and `Model` (the Element's own projection).
//!
//! ## Why it exists
//!
//! The verb is the producer the other Elements poll: a tree on disk without a
//! published digest leaves `Poll` refusing, and a facts pass without its
//! projection leaves the store's human view stale. One verb owns the whole
//! sequence so a caller cannot run half of it; each step is its own module so
//! the sequence is three calls.
//!
//! ## What it refuses
//!
//! - A publication that fails the build: the tree exists either way, and a
//!   missing record makes *consumers* refuse rather than proceed - the failure
//!   is fail-safe, which is why it is a warning and not an error.
//! - A step run on a failed compile: the three steps run only when `Server::Fn`
//!   succeeded.
//!
//! ## Schema index
//!
//! `Server` declares the verb and its three children: `Publish`, `Facts`,
//! `Model`.

pub mod Facts;

pub mod Model;

pub mod Publish;

/// Run `server`: compile the tree, publish the artefact, derive the facts,
/// refresh the projection.
pub async fn Fn() -> anyhow::Result<()> {
	let Outcome = crate::Server::Fn().await;

	if Outcome.is_ok() {
		let Store = super::Store::Path();

		Publish::Fn(&Store);

		Facts::Fn(&Store);

		Model::Fn(&Store);
	}

	Outcome
}
