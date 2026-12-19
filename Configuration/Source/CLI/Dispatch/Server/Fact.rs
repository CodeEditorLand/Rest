//! # CLI::Dispatch::Server::Fact: the fact tables a server build derives
//!
//! ## Contract
//!
//! - `Fn(Store: &str)`: scans the layout's source once through
//!   `Fact::Scan::Fn`, forgets the retired JSON `Services` projection, and
//!   writes every product fact table through `FactTable::Product`.
//! - `MUST` print `not written: {why}` on standard error and write nothing when
//!   the scan fails (mechanism: `Result` match).
//! - Refuses a kept `Services` artefact: the old projection is forgotten after
//!   a successful scan so `Poll` does not verify a vanished path (mechanism:
//!   `Store::Publish::Forget`).
//!
//! ## Limits
//!
//! - A failed forget is silent; only a `true` return prints the notice.
//! - The tables are written by `FactTable::Product`; this file reports no
//!   per-table outcome itself.

use crate::CLI::Dispatch::Fact::FactTable;

/// Scan the layout's source once, forget the retired `Services` projection,
/// and write the fact tables.
pub fn Fn(Store:&str) {
	match crate::Fact::Scan::Fn(&crate::Layout::Default::Fn()) {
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
