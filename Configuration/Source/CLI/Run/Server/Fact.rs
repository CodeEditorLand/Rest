//! # CLI::Run::Server::Fact: the fact tables a server build derives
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
//! - R17: when the store file is absent the function is an explicit no-op with
//!   a note (`facts\tstore absent ...; fact tables not written`) and creates
//!   nothing, so a build without `Knowledge.redb` stays without it.

use crate::CLI::Run::Fact::FactTable;

/// Scan the layout's source once, forget the retired `Services` projection,
/// and write the fact tables.
pub fn Fn(Store:&str) {
	// R17: the build must work without `Knowledge.redb`; when the store file
	// is absent the fact tables are not written (the scan still runs nowhere
	// and nothing is created) - an explicit no-op with a note.
	if !std::path::Path::new(Store).is_file() {
		println!("facts	store absent ({Store}); fact tables not written");

		return;
	}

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
