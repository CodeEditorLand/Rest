//! # CLI::Run::Service::Server::Fact: the fact tables a server build derives
//!
//! ## Contract
//!
//! - `Fn(Store: &str)`: scans the layout's source once through
//!   `Fact::Scan::Fn`, forgets the retired JSON `Services` projection, and
//!   writes every product and mined fact table into the shared `Knowledge.redb`
//!   store through `FactTable::Product::Fn` and `FactTable::Mine::Fn`. No
//!   scanned fact table is written as JSON.
//! - `MUST` print `not written: {why}` on standard error and write nothing when
//!   the scan fails (mechanism: `Result` match).
//! - Refuses a kept `Services` artefact: the old projection is forgotten after
//!   a successful scan so `Poll` does not verify a vanished path (mechanism:
//!   `Store::Runtime::Publish::Forget`).
//!
//! ## Limits
//!
//! - A failed forget is silent; only a `true` return prints the notice.
//! - The tables are written by `FactTable::Product::Fn` and
//!   `FactTable::Mine::Fn`; this file reports no per-table outcome itself.
//! - The server-reach package fact is published as typed
//!   `Store::Upstream::PackageReach` rows in the same store; no JSON fact file
//!   is written.

/// Scan the layout's source once, forget the retired `Services` projection,
/// and publish the typed product and mined fact tables into the store.
pub fn Fn(Store: &str) {
	let Outcome =
		match crate::Fact::Scan::Run::Fn::Fn(&crate::Layout::Default::Fn::Fn())
		{
			Ok(Outcome) => Outcome,

			Err(Why) => {
				eprintln!("not written: {Why}");

				return;
			},
		};

	// The packages each side reaches from the compiled tree's own entries:
	// the curation record for the dispersion (which side needs which
	// package). A package reached by no side is dead weight in the tree.
	let Paths = crate::Layout::Default::Fn::Fn();

	let Base = std::path::Path::new(Paths.Target).join(Paths.Out);

	let Sides = [
		("Server", "server-main.js"),
		("Webview", "vs/code/browser/workbench/workbench.js"),
		("Desktop", "vs/code/electron-browser/workbench/workbench.js"),
		("ExtHost", "vs/workbench/api/node/extensionHostProcess.js"),
	];

	let Packages = crate::Reach::Query::Packages::Fn(&Base, &Sides);

	// The placement superset (`Dependency::Fn` scans every compiled module)
	// knows the lazy packages the static reachability walk cannot see; mark
	// those `dynamic: true` so the facts record covers both.
	let Superset =
		crate::Server::Dependency::Fn(&Paths, &Base.to_string_lossy())
			.unwrap_or_default();

	let mut Rows: Vec<Store::Upstream::PackageReach::Type> = Packages
		.iter()
		.map(|(Name, Set)| {
			Store::Upstream::PackageReach::Type {
				Package: Name.clone(),

				Dynamic: false,

				Reachable: true,

				Sides: Set.iter().cloned().collect::<Vec<_>>(),
			}
		})
		.collect();

	for Each in &Superset {
		if Packages.contains_key(&Each.Name) {
			continue;
		}

		Rows.push(Store::Upstream::PackageReach::Type {
			Package: Each.Name.clone(),

			Dynamic: true,

			Reachable: false,

			Sides: Each.Sides.iter().cloned().collect::<Vec<_>>(),
		});
	}

	Rows.sort_by(|Left, Right| Left.Package.cmp(&Right.Package));

	match Store::Upstream::PackageReach::Write(
		std::path::Path::new(Store),
		&Rows,
	) {
		Ok(_) => {
			println!(
				"facts	packages	{} package(s) with sides -> Target/Knowledge.redb (PackageReach)",
				Rows.len()
			)
		},

		Err(Why) => eprintln!("facts	packages	not written: {Why}"),
	}

	// The earlier JSON projection named a file that no longer exists; remove
	// the artefact so `Poll` does not verify a vanished path.
	match Store::Runtime::Publish::Forget::Fn(
		std::path::Path::new(Store),
		"Rest",
		"Services",
	) {
		Ok(true) => {
			println!("forgot Rest Services (moved to the Service table)");
		},

		_ => {},
	}

	FactTable::Product::Fn(Store, &Outcome);

	FactTable::Mine::Fn(Store, &Outcome);

	if let Err(Why) = FactTable::Product::Seal_Digests(Store) {
		eprintln!("facts	store digests	not sealed: {Why}");
	}
}

use crate::CLI::Run::Inspect::Fact::FactTable;
