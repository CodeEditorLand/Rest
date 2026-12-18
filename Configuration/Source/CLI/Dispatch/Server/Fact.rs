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

use crate::CLI::Dispatch::FactTable;

/// Scan the pinned source once and write the fact tables.
pub fn Fn(Store:&str) {
	match crate::Facts::Scan::Fn(&crate::Layout::Default::Fn()) {
		Ok(Outcome) => {
			// The earlier JSON projection named a file that no longer
			// exists; remove the artefact so `Poll` does not verify a
			// vanished path.
			match Store::Publish::Forget(
				std::path::Path::new(Store),
				"Rest",
				"Services",
			) {
				Ok(true) => {
					println!(
						"forgot Rest Services (moved to the Service table)"
					);
				},

				_ => {},
			}

			FactTable::Product(Store, &Outcome);
		},

		Err(Why) => eprintln!("not written: {Why}"),
	}
}
