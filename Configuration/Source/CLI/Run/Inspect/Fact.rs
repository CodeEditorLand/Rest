//! # CLI::Run::Inspect::Fact: the `Fact` verb
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: one OXC walk over the pinned source, writing
//!   the product tables (`FactTable::Product::Fn`) and the mine tables
//!   (`FactTable::Mine::Fn`) - no tree rebuild.
//! - `MUST` carry the `Claimed` flag of an existing mined row onto the fresh
//!   scan.
//! - `MUST` refresh the derived key space (`Key::Collect`) after the writes.
//! - `MUST` reuse unchanged per-file facts through the shared
//!   `Hosted::FactScan` cache (on by default; a false `LAND_FACT_CACHE`
//!   disables it): a cold scan parses and collects every candidate file, a warm
//!   scan parses and collects only files whose content, declared kinds or
//!   merged enum/const table changed, and both produce the same outcome rows.
//! - `MUST` publish only changed rows into `Target/Knowledge.redb`: the `Store`
//!   family writers diff each encoded row against its stored bytes, remove
//!   stale keys and leave unchanged rows untouched, while the table digest,
//!   projection metadata and commitlog write set stay identical to a full
//!   replace.
//! - Prints the scan counters (`scan\t...`), the scan wall time
//!   (`scan_total\t...`) and the publish/commit wall times (`publish\t...`) as
//!   diagnostics; none of them is part of the committed snapshot.
//! - Refuses a scan error or any failed required fact pass (mechanism:
//!   `anyhow::Result`; required passes go through `Record::Require`, every
//!   failure is collected, and the verb returns an error after the remaining
//!   passes run); non-fatal store-table writes are reported through `Record`
//!   (`not written: {why}` on failure), and reducer errors are printed rather
//!   than returned.
//!
//! ## Limits
//!
//! - It also writes the remaining store tables (`mined`, `extensions`,
//!   `require`, `surfaces`) and runs the `Position::Derive`, `S2::Reflow` and
//!   `Key::Collect` reducers; their failures are printed to stderr and do not
//!   fail the verb.
//! - Every scanned fact table (`services`, `consumers`, `channels`, `schemas`,
//!   `proxies`, `conditions`, `commands`, `keybindings`, `extensionpoints`,
//!   `menus`, `statefamilies`, `events`, `surfaces`, `mined`) is published as
//!   typed rows into the shared `Knowledge.redb` store by `FactTable::Mine` and
//!   `FactTable::Product`; no store-backed scanned table is written as JSON.
//!   `promptLocations`, `constants`, `routeShell`, `lifecyclePhase`,
//!   `effectClaims`, `tauriConfig`, `contributions` and `packages` are
//!   published as typed `Store::Upstream` rows in the same pass, together with
//!   the `vscode-*` side-pass facts and the scan coverage (`FactScan` row); the
//!   fact snapshot lives in the typed `FactSnapshot` row and no staged
//!   `Generated/Fact` JSON table is written.
//! - Every side pass (the typed store publishes above and the staged
//!   `vscodeSchema` files) is required: a failure prints `not written: {why}`
//!   and fails the verb, so `Maintain Infer` cannot accept a partial fact tree.
//! - It reflects Sky's `ShellTable` into the typed
//!   `Store::Upstream::RouteShell` rows because that source lies outside the
//!   pinned VS Code source scan.
//! - It reflects VS Code's `LifecyclePhase` enum into the typed
//!   `Store::Upstream::LifecyclePhase` rows as its own side pass.
//! - It derives VS Code's language-feature schema through the borrowed parser
//!   and publishes the typed `Store::Upstream::VSCode*` rows (protocol, schema,
//!   declared types, API signature rows and the `vscode.d.ts`
//!   inventory/surface) in the shared store as its own side pass, together with
//!   the typed Mountain compile-time projection; the existing fact tables and
//!   pins are not changed.
//! - It derives `Require` rows from `Require/Binaries.json` and
//!   `Require/Packages.json` under the Land root and writes the `Require` table
//!   so `Require_Current` compares against fresh input.
//! - It reads promoted `FactKind` rows from the store; it does not write them.

pub mod FactTable;

/// Run `facts`: one scan of the pinned source, writing the fact tables.
pub fn Fn() -> anyhow::Result<()> {
	let Store = super::super::Service::Store::Path();

	// One staged generation: every writer below writes into the staging
	// directory and `Commit` replaces the final tables atomically (temporary
	// sibling + rename) with the manifest written last. A failed or partial
	// pass drops the stage and leaves the committed fact tree untouched.
	let Stage = crate::Fact::Stage::Begin(
		std::path::Path::new("Generated/Fact"),
		std::path::Path::new(&Store),
	)
	.map_err(anyhow::Error::msg)?;

	let mut Kinds = crate::Fact::Analysis::Kinds::Defaults::Fn();

	for Row in R!(Store::Knowledge::FactKind::Read(std::path::Path::new(&Store)) |> Default)
	{
		if Row.Claimed && !Kinds.iter().any(|Each| Each.ID == Row.ID) {
			Kinds.push(Row);
		}
	}

	let Clock = Hosted::Time::System_Clock::New();

	let Scan_Started = Clock.Uptime();

	let Outcome = crate::Fact::Scan::Run::With::Fn(
		&crate::Layout::Default::Fn::Fn(),
		&Kinds,
	)?;

	let Scan_Ms = Clock.Uptime().saturating_sub(Scan_Started).as_millis();

	// Typed scan counters and phase timings: one diagnostic line on stdout;
	// the committed manifest and table schema are unchanged.
	println!("scan\t{}", Outcome.Stats.Line());

	println!("scan_total\tms={Scan_Ms}");

	let Matched = Outcome
		.Matched
		.iter()
		.map(|(ID, Count)| format!("{ID}={Count}"))
		.collect::<Vec<_>>()
		.join(" ");

	println!("matched\t{Matched}");

	let Publish_Started = Clock.Uptime();

	FactTable::Mine::Fn(&Store, &Outcome);

	FactTable::Product::Fn(&Store, &Outcome);

	// Required generated-fact failures are collected so every pass still runs
	// and reports, then the verb returns an error naming each failed pass.
	let mut Failures:Vec<String> = Vec::new();

	// The store-backed scanned fact tables were published as typed rows into
	// the store by `Mine` and `Product` above. `Tree` publishes the reflected
	// `promptLocations` and `constants` rows into the same store and writes
	// only the scan coverage metadata; the side passes below add the remaining
	// reflected facts as typed store rows.
	if let Err(Why) = Record::Require::Fn(
		"facts-tree",
		FactTable::Tree::Fn(std::path::Path::new(&Store), &Outcome),
	) {
		Failures.push(Why);
	}

	// Sky's `ShellTable` lives outside the pinned VS Code source scan, so
	// reflect it as its own side pass into the generated fact tree.
	let RouteShell =
		crate::Fact::Upstream::RouteShell::Fn::Fn(std::path::Path::new(
			"../Sky/Source/Shell/RouteShell/Value/ShellTable.ts",
		))
		.and_then(|Rows| {
			crate::Fact::Upstream::RouteShell::Write::Fn(
				std::path::Path::new(&Store),
				&Rows,
			)
		});

	if let Err(Why) = Record::Require::Fn("routeShell", RouteShell) {
		Failures.push(Why);
	}

	// VS Code's `LifecyclePhase` enum is reflected through the same non-scan
	// side pass into the generated fact tree.
	let LifecyclePhase = crate::Fact::Upstream::LifecyclePhase::Fn(std::path::Path::new(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/lifecycle/common/lifecycle.ts",
	))
		.and_then(|Rows| {
			crate::Fact::Upstream::LifecyclePhase::Write::Fn(
				std::path::Path::new(&Store),

				&Rows,
			)
		});

	if let Err(Why) = Record::Require::Fn("lifecyclePhase", LifecyclePhase) {
		Failures.push(Why);
	}

	// Mountain's Track/Effect claim table is reflected from the domain
	// modules' `Matches` arms and resolved against the IPC wire vocabulary.
	let EffectClaims = crate::Fact::Upstream::EffectClaims::Fn::Fn(
		std::path::Path::new(
			"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
		),
		std::path::Path::new(
			"../Common/Configuration/Source/Workbench/IPC/Channel.rs",
		),
	)
	.and_then(|Rows| {
		crate::Fact::Upstream::EffectClaims::Contract::Write::Fn(
			std::path::Path::new(&Store),
			&Rows,
		)
	});

	if let Err(Why) = Record::Require::Fn("effectClaims", EffectClaims) {
		Failures.push(Why);
	}

	// Mountain's `tauri.conf.json` also lies outside the pinned VS Code source
	// scan, so reflect it into the generated fact tree as its own side pass.
	let TauriConfig = crate::Fact::Upstream::TauriConfig::Fn(
		std::path::Path::new("../Mountain/tauri.conf.json"),
	)
	.and_then(|Rows| {
		crate::Fact::Upstream::TauriConfig::Write::Fn(
			std::path::Path::new(&Store),
			&Rows,
		)
	});

	if let Err(Why) = Record::Require::Fn("tauriConfig", TauriConfig) {
		Failures.push(Why);
	}

	// VS Code's language-feature schema is derived through the borrowed parser
	// and written into the generated fact tree as its own side pass, together
	// with the declared API, protocol, type tables and the `vscode.d.ts`
	// inventory.
	if let Err(Why) = Record::Require::Fn(
		"vscodeSchema",
		crate::Fact::Upstream::VSCodeSchema::Fn::Fn(std::path::Path::new(
			&Store,
		)),
	) {
		Failures.push(Why);
	}

	// VS Code's contribution declarations (built-in extension manifests plus
	// source-declared configuration keys, views, context keys, API proposals
	// and the workbench module import graph) are one side pass over the same
	// pinned Editor tree.
	let Contribution = crate::Fact::Upstream::Contribution::Fn::Fn(
		std::path::Path::new(crate::Layout::Default::Fn::Fn().Dependency),
	)
	.and_then(|Rows| {
		crate::Fact::Upstream::Contribution::Write::Fn(
			std::path::Path::new(&Store),
			&Rows,
		)?;

		// The typed store rows are the canonical stored form. Derive both
		// projections from the value read back from the store, so this writer
		// and the `Facts::Check` validator (which reads the same stored value)
		// derive from one input instead of the raw scan object.
		let Stored =
			Store::Upstream::Contribution::Value(std::path::Path::new(&Store))?;

		// One typed configuration model projected from the same fact: keys,
		// types, defaults, scopes, descriptions and enums with a provenance
		// header and drift/exhaustiveness findings. `Write` refuses any error
		// finding, writes the typed Rust projection into Mountain's generated
		// tree only when the bytes changed, and publishes the same rows into the
		// shared redb derived store (`Kind::ConfigurationModel`) in the same
		// stage. No JSON artifact is emitted for this model.
		crate::Fact::Upstream::Contribution::ConfigurationModel::Write(
			std::path::Path::new("../Mountain/Configuration/Generated"),
			std::path::Path::new(&Store),
			&Stored,
		)?;

		// One typed contribution registry from the same contribution fact plus
		// the typed command, menu, keybinding and route rows already in the
		// knowledge store. It emits the Rust registry consumed by Mountain's
		// command module into Mountain's generated tree and the TypeScript
		// registry for Sky, write-if-changed, with a drift check that re-derives
		// both.
		crate::Fact::Upstream::Contribution::Projection::Write(
			std::path::Path::new("../Mountain/Configuration/Generated"),
			std::path::Path::new("../Sky/Source/Generated"),
			std::path::Path::new(&Store),
			&Stored,
		)
	});

	if let Err(Why) = Record::Require::Fn("contributions", Contribution) {
		Failures.push(Why);
	}

	// Keep the claims a review already made: re-mining refreshes the counts
	// and the sample but never unclaims a motif.
	let Existing = R!(Store::Knowledge::Mined::Read(std::path::Path::new(&Store)) |> Default);

	let mut Mined = Outcome.Mined;

	for Row in &mut Mined {
		if Existing.iter().any(|Prev| Prev.Motif == Row.Motif && Prev.Claimed) {
			Row.Claimed = true;
		}
	}

	Record::Plain::Fn(
		"mined",
		Store::Knowledge::Mined::Write(std::path::Path::new(&Store), &Mined),
	);

	// The built-in extension catalogue: one derivation over the pinned
	// manifests, written to the store so the compile step, the runtime
	// package placement and the package manifest gate read one answer.
	let Catalog =
		crate::Extension::Catalog::Fn::Fn(&crate::Layout::Default::Fn::Fn());

	Record::Scoped::Fn(
		"extensions",
		crate::Extension::Catalog::Write::Fn(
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

		Record::Plain::Fn(
			"require",
			Store::Runtime::Require::Derive(&Root)
				.and_then(|Rows| Store::Runtime::Require::Write(Path, &Rows)),
		);
	}

	// The manifest contributions join the surface inventory written by the
	// product pass: merge by id so neither table replaces the other.
	{
		let Path = std::path::Path::new(&Store);

		let mut All = R!(Store::Inventory::Surface::Read(Path) |> Default);

		All.extend(Catalog.Surfaces.clone());

		All.sort_by(|A, B| A.ID.cmp(&B.ID));

		All.dedup_by(|A, B| A.ID == B.ID);

		Record::Plain::Fn(
			"surfaces",
			Store::Inventory::Surface::Write(Path, &All),
		);
	}

	// The facts pass rewrote the state families and events the position table
	// derives from; derive it before the key space is refreshed.
	match Store::Flow::Reducer::Run(
		std::path::Path::new(&Store),
		"Position::Derive",
	) {
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("position not derived: {Why}"),
	}

	// Reflow the S2 rows so their covers and digests match their paths after
	// the scan.
	match Store::Flow::Reducer::Run(std::path::Path::new(&Store), "S2::Reflow")
	{
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("S2 rows not reflowed: {Why}"),
	}

	// The facts pass changed tables; refresh the derived key space so the
	// store stays consistent for the next gate.
	match Store::Flow::Reducer::Run(
		std::path::Path::new(&Store),
		"Key::Collect",
	) {
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("keys not collected: {Why}"),
	}

	// Seal the canonical digests of every store-backed scanned table after the
	// last scanned table write (including the extension surface merge), so
	// `Facts::Check` detects drift without a JSON manifest of the retired
	// tables.
	Record::Plain::Fn(
		"store-digests",
		FactTable::Product::Seal_Digests(&Store),
	);

	let Publish_Ms = Clock.Uptime().saturating_sub(Publish_Started).as_millis();

	if !Failures.is_empty() {
		return Err(anyhow::anyhow!(
			"required facts failed: {}",
			Failures.join("; ")
		));
	}

	// Every required pass wrote into the staging directory; commit the tables
	// atomically and write the manifest last as the commit marker.
	let Commit_Started = Clock.Uptime();

	Stage
		.Commit(Outcome.Scanned, Outcome.Skipped)
		.map_err(anyhow::Error::msg)?;

	let Commit_Ms = Clock.Uptime().saturating_sub(Commit_Started).as_millis();

	println!("publish\tpublish_ms={Publish_Ms} commit_ms={Commit_Ms}");

	println!(
		"facts committed: Target/Knowledge.redb (FactSnapshot/FactScan rows)"
	);

	Ok(())
}

use super::super::Service::Record;
