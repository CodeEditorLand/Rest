//! # CLI::Run::Fact: the `Fact` verb
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: one OXC walk over the pinned source, writing
//!   the product tables (`FactTable::Product::Fn`) and the mine tables
//!   (`FactTable::Mine::Fn`) - no tree rebuild.
//! - `MUST` carry the `Claimed` flag of an existing mined row onto the fresh
//!   scan.
//! - `MUST` refresh the derived key space (`Key::Collect`) after the writes.
//! - Refuses a scan error (mechanism: `anyhow::Result`); every table write is
//!   reported through `Record` (`not written: {why}` on failure), and reducer
//!   errors are printed rather than returned.
//!
//! ## Limits
//!
//! - It also derives extensions, surfaces, position and S2 reflow as side
//!   passes; their failures are printed to stderr and do not fail the verb.
//! - It also reflects Sky's `ShellTable` into `Generated/Fact/routeShell.json`
//!   because that file lies outside the pinned VS Code source scan.
//! - It also reflects VS Code's `LifecyclePhase` enum into
//!   `Generated/Fact/lifecyclePhase.json` as its own side pass.
//! - It derives VS Code's language-feature schema through the borrowed parser
//!   into `Generated/Fact/vscode-schema.json` as its own side pass.
//! - The same side pass writes the declared tables
//!   `Generated/Fact/vscode-api.json`, `Generated/Fact/vscode-protocol.json`
//!   and `Generated/Fact/vscode-types.json`, plus the `vscode.d.ts` inventory
//!   `Generated/Fact/vscode-dts.json`, beside it; the existing fact tables and
//!   pins are not changed.
//! - It derives `Require` rows from `Require/Binaries.json` and
//!   `Require/Packages.json` under the Land root and writes the `Require` table
//!   so `Require_Current` compares against fresh input.
//! - It reads promoted `FactKind` rows from the store; it does not write them.

use super::Record;

pub mod FactTable;

/// Run `facts`: one scan of the pinned source, writing the fact tables.
pub fn Fn() -> anyhow::Result<()> {
	let Store = super::Store::Path();

	let mut Kinds = crate::Fact::Kinds::Defaults();

	for Row in
		R!(Store::FactKind::Read(std::path::Path::new(&Store)) |> Default)
	{
		if Row.Claimed && !Kinds.iter().any(|Each| Each.ID == Row.ID) {
			Kinds.push(Row);
		}
	}

	let Outcome =
		crate::Fact::Scan::With(&crate::Layout::Default::Fn(), &Kinds)?;

	let Matched = Outcome
		.Matched
		.iter()
		.map(|(ID, Count)| format!("{ID}={Count}"))
		.collect::<Vec<_>>()
		.join(" ");

	println!("matched\t{Matched}");

	FactTable::Mine::Fn(&Store, &Outcome);

	FactTable::Product::Fn(&Store, &Outcome);

	// The store-less consumers read the generated fact tree, so the `facts`
	// verb writes it beside the store tables.
	Record::Plain(
		"facts-tree",
		FactTable::Tree::Fn(std::path::Path::new("Generated/Fact"), &Outcome),
	);

	// Sky's `ShellTable` lives outside the pinned VS Code source scan, so
	// reflect it as its own side pass into the generated fact tree.
	let RouteShell = crate::Fact::RouteShell::Fn(std::path::Path::new(
		"../Sky/Source/Shell/RouteShell.ts",
	))
	.and_then(|Rows| {
		crate::Fact::RouteShell::Write::Fn(
			std::path::Path::new("Generated/Fact"),
			&Rows,
		)
	});

	Record::Plain("routeShell", RouteShell);

	// VS Code's `LifecyclePhase` enum is reflected through the same non-scan
	// side pass into the generated fact tree.
	let LifecyclePhase = crate::Fact::LifecyclePhase::Fn(std::path::Path::new(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/lifecycle/common/lifecycle.ts",
	))
	.and_then(|Rows| {
		crate::Fact::LifecyclePhase::Write::Fn(
			std::path::Path::new("Generated/Fact"),

			&Rows,
		)
	});

	Record::Plain("lifecyclePhase", LifecyclePhase);

	// Mountain's Track/Effect claim table is reflected from the domain
	// modules' `Matches` arms and resolved against the IPC wire vocabulary.
	let EffectClaims = crate::Fact::EffectClaims::Fn(
		std::path::Path::new(
			"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
		),
		std::path::Path::new("../Common/Configuration/Source/IPC/Channel.rs"),
	)
	.and_then(|Rows| {
		crate::Fact::EffectClaims::Write::Fn(
			std::path::Path::new("Generated/Fact"),
			&Rows,
		)
	});

	Record::Plain("effectClaims", EffectClaims);

	// Mountain's `tauri.conf.json` also lies outside the pinned VS Code source
	// scan, so reflect it into the generated fact tree as its own side pass.
	let TauriConfig = crate::Fact::TauriConfig::Fn(std::path::Path::new(
		"../Mountain/tauri.conf.json",
	))
	.and_then(|Rows| {
		crate::Fact::TauriConfig::Write::Fn(
			std::path::Path::new("Generated/Fact"),
			&Rows,
		)
	});

	Record::Plain("tauriConfig", TauriConfig);

	// VS Code's language-feature schema is derived through the borrowed parser
	// and written into the generated fact tree as its own side pass, together
	// with the declared API, protocol, type tables and the `vscode.d.ts`
	// inventory.
	Record::Plain(
		"vscodeSchema",
		crate::Fact::VSCodeSchema::Fn(std::path::Path::new("Generated/Fact")),
	);

	// Keep the claims a review already made: re-mining refreshes the counts
	// and the sample but never unclaims a motif.
	let Existing =
		R!(Store::Mined::Read(std::path::Path::new(&Store)) |> Default);

	let mut Mined = Outcome.Mined;

	for Row in &mut Mined {
		if Existing.iter().any(|Prev| Prev.Motif == Row.Motif && Prev.Claimed) {
			Row.Claimed = true;
		}
	}

	Record::Plain(
		"mined",
		Store::Mined::Write(std::path::Path::new(&Store), &Mined),
	);

	// The built-in extension catalogue: one derivation over the pinned
	// manifests, written to the store so the compile step, the runtime
	// package placement and the package manifest gate read one answer.
	let Catalog = crate::Extension::Catalog::Fn(&crate::Layout::Default::Fn());

	Record::Scoped(
		"extensions",
		crate::Extension::Catalog::Write(
			std::path::Path::new(&Store),
			&Catalog,
		),
		Catalog.Scanned,
		Catalog.Skipped,
	);

	// The authored Require/*.json files stay the input; record what they say
	// so `Require_Current` can compare the store against a fresh derivation.
	{
		let Path = std::path::Path::new(&Store);

		let Root = Path
			.parent()
			.and_then(std::path::Path::parent)
			.map(std::path::Path::to_path_buf)
			.unwrap_or_else(|| std::path::PathBuf::from("."));

		Record::Plain(
			"require",
			Store::Require::Derive(&Root)
				.and_then(|Rows| Store::Require::Write(Path, &Rows)),
		);
	}

	// The manifest contributions join the surface inventory written by the
	// product pass: merge by id so neither table replaces the other.
	{
		let Path = std::path::Path::new(&Store);

		let mut All = R!(Store::Surface::Read(Path) |> Default);

		All.extend(Catalog.Surfaces.clone());

		All.sort_by(|A, B| A.ID.cmp(&B.ID));

		All.dedup_by(|A, B| A.ID == B.ID);

		Record::Plain("surfaces", Store::Surface::Write(Path, &All));
	}

	// The facts pass rewrote the state families and events the position table
	// derives from; derive it before the key space is refreshed.
	match Store::Reducer::Run(std::path::Path::new(&Store), "Position::Derive")
	{
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("position not derived: {Why}"),
	}

	// Reflow the S2 rows so their covers and digests match their paths after
	// the scan.
	match Store::Reducer::Run(std::path::Path::new(&Store), "S2::Reflow") {
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("S2 rows not reflowed: {Why}"),
	}

	// The facts pass changed tables; refresh the derived key space so the
	// store stays consistent for the next gate.
	match Store::Reducer::Run(std::path::Path::new(&Store), "Key::Collect") {
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("keys not collected: {Why}"),
	}

	Ok(())
}
