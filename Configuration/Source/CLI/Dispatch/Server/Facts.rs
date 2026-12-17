//! # CLI::Dispatch::Server::Facts: the fact tables a server build derives
//!
//! ## What this is
//!
//! One OXC pass over the pinned source, writing every fact table the server
//! product owns: services, channels, commands, keybindings, state families,
//! events, conditions, proxies and schemas.
//!
//! ## Why it exists
//!
//! The tree and its facts are produced by the same build: a server tree on
//! disk whose fact tables were not refreshed describes an older source. The
//! step is separate from publishing and from the model projection so the
//! verb's order is three calls.
//!
//! ## What it refuses
//!
//! - A table write that is silently dropped: every write is reported through
//!   `Record`, which prints `not written: {why}` on failure.
//! - A vanished artefact kept: the earlier JSON `Services` projection is
//!   forgotten so `Poll` does not verify a path that no longer exists.

use crate::CLI::Dispatch::Record;

/// Scan the pinned source once and write the fact tables.
pub fn Fn(Store:&str) {
	match crate::Facts::Scan::Fn(&crate::Layout::Default::Fn()) {
		Ok(Outcome) => {
			// The earlier JSON projection named a file that no longer
			// exists; remove the artefact so `Poll` does not verify a
			// vanished path.
			if let Ok(true) = Store::Publish::Forget(
				std::path::Path::new(Store),
				"Rest",
				"Services",
			) {
				println!("forgot Rest Services (moved to the Service table)");
			}

			let Scanned = Outcome.Scanned;

			let Skipped = Outcome.Skipped;

			Record::Scoped(
				"services",
				Store::Service::Write_With(
					std::path::Path::new(Store),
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
					std::path::Path::new(Store),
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
					std::path::Path::new(Store),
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
					std::path::Path::new(Store),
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
					std::path::Path::new(Store),
					&Outcome.StateFamilies,
				),
			);

			Record::Plain(
				"events",
				Store::Event::Write(
					std::path::Path::new(Store),
					&Outcome.Events,
				),
			);

			Record::Scoped(
				"conditions",
				Store::Condition::Write_With(
					std::path::Path::new(Store),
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
					std::path::Path::new(Store),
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
					std::path::Path::new(Store),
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
}
