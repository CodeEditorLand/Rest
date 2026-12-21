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
//! - R17: the scanned fact tables are also written to the generated tree
//!   `Generated/Facts/*.json` (no store needed); when the store file is absent
//!   only the tree is written and the function prints `facts	store absent ...;
//!   store fact tables not written (generated tree written)`, creating no
//!   store.

use crate::CLI::Run::Fact::FactTable;

/// Scan the layout's source once, write the generated fact tree, forget the
/// retired `Services` projection, and write the store fact tables.
pub fn Fn(Store:&str) {
	let Outcome = match crate::Fact::Scan::Fn(&crate::Layout::Default::Fn()) {
		Ok(Outcome) => Outcome,

		Err(Why) => {
			eprintln!("not written: {Why}");

			return;
		},
	};

	// R17: the facts exist as a generated tree so consumers can read them
	// without `Knowledge.redb`.
	let Tree = std::path::Path::new("Generated/Facts");

	match FactTable::Tree(Tree, &Outcome) {
		Ok(Count) => {
			println!(
				"facts	tree	{Count} table(s) written to {}",
				Tree.display()
			);
		},

		Err(Why) => eprintln!("facts	tree	not written: {Why}"),
	}

	// R17: the generated tree is the default; the store rows are written only
	// when the legacy store path is enabled (`LAND_STORE_LEGACY=1`) and the
	// store exists - nothing is created otherwise.
	if !(crate::Model::Facts::Legacy() && std::path::Path::new(Store).is_file())
	{
		println!(
			"facts	store legacy disabled or absent ({Store}); store fact \
			 tables not written (generated tree written)"
		);

		return;
	}

	// The earlier JSON projection named a file that no longer exists; remove
	// the artefact so `Poll` does not verify a vanished path.
	match Store::Publish::Forget(
		std::path::Path::new(Store),
		"Rest",
		"Services",
	) {
		Ok(true) => {
			println!("forgot Rest Services (moved to the Service table)");
		},

		_ => {},
	}

	FactTable::Product(Store, &Outcome);
}
