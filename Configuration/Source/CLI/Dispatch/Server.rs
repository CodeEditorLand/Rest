//! # CLI::Dispatch::Server: the `server` verb
//!
//! ## What this is
//!
//! Compiles the VS Code server tree (`Server::Fn`), then publishes what the
//! build produced: the `Tree` artefact, the `Notice` derivation, the fact
//! tables from one OXC pass, and the Element's own `Model` projection.
//!
//! ## Why it exists
//!
//! The verb is the producer the other Elements poll: a tree on disk without a
//! published digest leaves `Poll` refusing, and a facts pass without its
//! projection leaves the store's human view stale. One verb owns the whole
//! sequence so a caller cannot run half of it.
//!
//! ## What it refuses
//!
//! - A publication that fails the build: the tree exists either way, and a
//!   missing record makes *consumers* refuse rather than proceed - the failure
//!   is fail-safe, which is why it is a warning and not an error.
//! - A phantom artefact: the address published is the layout's own `Target`,
//!   never a repo-relative guess resolved against the process's cwd.
//! - A table write that is silently dropped: every write is reported through
//!   `Record`, which prints `not written: {why}` on failure.

use super::Record;

/// Run `server`: compile the tree, publish the artefact, derive the facts.
pub async fn Fn() -> anyhow::Result<()> {
	let Outcome = crate::Server::Fn().await;

	// Say what was built, so the next Element's Notice can be satisfied. A
	// failure here does not fail the build: the tree exists either way, and
	// a missing record makes *consumers* refuse rather than making them
	// proceed - the failure is fail-safe, which is why it is a warning and
	// not an error.
	if Outcome.is_ok() {
		let Store = std::env::var("LAND_STORE")
			.unwrap_or_else(|_| String::from("../../Target/Knowledge.redb"));

		// The variant this build produced; empty means "any" to a consumer.
		let Variant = R!(std::env::var("Product") |> Default);

		// The address the build actually wrote to, from the layout that
		// wrote it. A repo-relative guess resolved against this process's
		// working directory (`Element/Output`) and named a path that does
		// not exist - which the refusal caught rather than recording a
		// phantom artefact.
		let At = crate::Layout::Default::Fn().Target;

		match Store::Publish::Fn(
			std::path::Path::new(&Store),
			"Rest",
			"Tree",
			&At,
			&Variant,
		) {
			Ok(Published) => {
				println!(
					"published {} {} digest {}",
					Published.Element, Published.Kind, Published.Digest
				)
			},

			Err(Why) => eprintln!("not published: {Why}"),
		}

		// The derivation, written down: the same declaration the macro
		// expanded into this crate, as a file a reader can diff and a
		// consumer can verify.
		let Text = Store::Derive::Notice("Rest", &[]);

		match Text {
			Ok(Text) => {
				let At =
					std::path::Path::new(crate::Layout::Default::Projection)
						.join("Notice")
						.join("Rest.rs");

				match Store::Project::Fn(
					std::path::Path::new(&Store),
					&At,
					"Rest",
					"Notice",
					&Text,
				) {
					Ok(Projected) => {
						println!(
							"projected {} {} digest {}",
							Projected.Element, Projected.Kind, Projected.Digest
						)
					},

					Err(Why) => eprintln!("not projected: {Why}"),
				}
			},

			Err(Why) => eprintln!("not projected: {Why}"),
		}

		// One OXC pass over the pinned source feeds every fact table.
		match crate::Facts::Scan::Fn(&crate::Layout::Default::Fn()) {
			Ok(Outcome) => {
				// The earlier JSON projection named a file that no longer
				// exists; remove the artefact so `Poll` does not verify a
				// vanished path.
				if let Ok(true) = Store::Publish::Forget(
					std::path::Path::new(&Store),
					"Rest",
					"Services",
				) {
					println!(
						"forgot Rest Services (moved to the Service table)"
					);
				}

				let Scanned = Outcome.Scanned;

				let Skipped = Outcome.Skipped;

				Record::Scoped(
					"services",
					Store::Service::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Services,
						Scanned,
						Skipped,
						"rest:oxc:createDecorator",
						"services",
					),
					Scanned,
					Skipped,
				);

				Record::Scoped(
					"channels",
					Store::Channel::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Channels,
						Scanned,
						Skipped,
						"rest:oxc:registerChannel",
						"channels",
					),
					Scanned,
					Skipped,
				);

				Record::Scoped(
					"commands",
					Store::Command::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Commands,
						Scanned,
						Skipped,
						"rest:oxc:registerCommand",
						"commands",
					),
					Scanned,
					Skipped,
				);

				Record::Scoped(
					"keybindings",
					Store::Keybinding::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Keybindings,
						Scanned,
						Skipped,
						"rest:oxc:registerKeybinding",
						"keybindings",
					),
					Scanned,
					Skipped,
				);

				Record::Plain(
					"statefamilies",
					Store::StateFamily::Write(
						std::path::Path::new(&Store),
						&Outcome.StateFamilies,
					),
				);

				Record::Plain(
					"events",
					Store::Event::Write(
						std::path::Path::new(&Store),
						&Outcome.Events,
					),
				);

				Record::Scoped(
					"conditions",
					Store::Condition::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Conditions,
						Scanned,
						Skipped,
						"rest:oxc:condition",
						"conditions",
					),
					Scanned,
					Skipped,
				);

				Record::Scoped(
					"proxies",
					Store::Proxy::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Proxies,
						Scanned,
						Skipped,
						"rest:oxc:createProxyIdentifier",
						"proxies",
					),
					Scanned,
					Skipped,
				);

				Record::Scoped(
					"schemas",
					Store::Schema::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Schemas,
						Scanned,
						Skipped,
						"rest:oxc:declaration",
						"schemas",
					),
					Scanned,
					Skipped,
				);
			},

			Err(Why) => eprintln!("not written: {Why}"),
		}

		// Rest's own model projection: how the facts were derived, written
		// in the shared Model template's shape for git review.
		let ElementDir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

		let Revision = std::env::var("LAND_REVISION")
			.unwrap_or_else(|_| String::from("working-tree"));

		match crate::Model::Emit(
			std::path::Path::new(&Store),
			ElementDir,
			&Revision,
		) {
			Ok(Paths) => {
				for At in Paths {
					println!("model\tprojected {}", At.display());
				}
			},

			Err(Why) => eprintln!("not projected: {Why}"),
		}
	}

	Outcome
}
