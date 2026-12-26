//! # CLI::Run::Service::Server::Fact: the fact tables a server build derives
//!
//! ## Contract
//!
//! - `Fn(Store: &str)`: scans the layout's source once through
//!   `Fact::Scan::Fn`, forgets the retired JSON `Services` projection, and
//!   writes every product fact table through `FactTable::Product::Fn`.
//! - `MUST` print `not written: {why}` on standard error and write nothing when
//!   the scan fails (mechanism: `Result` match).
//! - Refuses a kept `Services` artefact: the old projection is forgotten after
//!   a successful scan so `Poll` does not verify a vanished path (mechanism:
//!   `Store::Runtime::Publish::Forget`).
//!
//! ## Limits
//!
//! - A failed forget is silent; only a `true` return prints the notice.
//! - The tables are written by `FactTable::Product::Fn`; this file reports no
//!   per-table outcome itself.
//! - R17: the scanned fact tables are also written to the generated tree
//!   `Generated/Fact/*.json` (no store needed); when the store file is absent
//!   only the tree is written and the function prints `facts	store absent ...;
//!   store fact tables not written (generated tree written)`, creating no
//!   store.

/// Scan the layout's source once, write the generated fact tree, forget the
/// retired `Services` projection, and write the store fact tables.
pub fn Fn(Store:&str) {

	let Outcome =
		match crate::Fact::Scan::Run::Fn::Fn(&crate::Layout::Default::Fn::Fn())

		{
			Ok(Outcome) => Outcome,

			Err(Why) => {
				eprintln!("not written: {Why}");

				return;
			},
		};

	// R17: the facts exist as a generated tree so consumers can read them
	// without `Knowledge.redb`.
	let Tree = std::path::Path::new("Generated/Fact");

	match FactTable::Tree::Fn(Tree, &Outcome) {
		Ok(Count) => {
			println!(
				"facts	tree	{Count} table(s) written to {}",

				Tree.display()
			);
		},

		Err(Why) => eprintln!("facts	tree	not written: {Why}"),
	}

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

	let mut Rows:Vec<serde_json::Value> = Packages
		.iter()
		.map(|(Name, Set)| {
			serde_json::json!({
				"package": Name,
				"reachable": true,
				"sides": Set.iter().cloned().collect::<Vec<_>>(),
			})
		})
		.collect();

	for Each in &Superset {
		if Packages.contains_key(&Each.Name) {
			continue;
		}

		Rows.push(serde_json::json!({
			"dynamic": true,
			"package": Each.Name,
			"reachable": false,
			"sides": Each.Sides.iter().cloned().collect::<Vec<_>>(),
		}));
	}

	Rows.sort_by(|Left, Right| {
		let A = Left["package"].as_str().unwrap_or("");

		A.cmp(Right["package"].as_str().unwrap_or(""))
	});

	match serde_json::to_string_pretty(&Rows) {
		Ok(Text) => {
			match std::fs::write(Tree.join("packages.json"), Text) {
				Ok(_) => {
					println!(
						"facts	packages	{} package(s) with sides -> {}/packages.json",

						Rows.len(),

						Tree.display()
					)
				},

				Err(Why) => eprintln!("facts	packages	not written: {Why}"),
			}
		},

		Err(Why) => eprintln!("facts	packages	not written: {Why}"),
	}

	// R17: the generated tree is the default; the store rows are written only
	// when the legacy store path is enabled (`LAND_STORE_LEGACY=1`) and the
	// store exists - nothing is created otherwise.
	if !(crate::Model::Fact::Legacy::Fn()
		&& std::path::Path::new(Store).is_file())

	{
		println!(
			"facts	store legacy disabled or absent ({Store}); store fact \
			 tables not written (generated tree written)"
		);

		return;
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
}

use crate::CLI::Run::Inspect::Fact::FactTable;
