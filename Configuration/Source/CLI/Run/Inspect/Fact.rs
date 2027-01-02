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
//!   Cache keys carry the semantic schema/collector/codec version, not the
//!   running binary's size or modification time, so a rebuilt `Rest` binary
//!   with unchanged extraction semantics stays warm.
//! - `MUST` publish only changed rows into `Target/Knowledge.redb`: the `Store`
//!   family writers diff each encoded row against its stored bytes, remove
//!   stale keys and leave unchanged rows untouched, while the table digest,
//!   projection metadata and commitlog write set stay identical to a full
//!   replace. The per-file cache commits buffered records in bounded batches,
//!   each scanned table is written by one owner (`Product` or `Mine`).
//! - `MUST` publish every required side-pass row table (`facts-tree`,
//!   `routeShell`, `lifecyclePhase`, `effectClaims`, `tauriConfig`,
//!   `contributions` rows, `extensions`, `require`, `vscodeSchema`,
//!   `vscodeProcessModel`) in one batched `Store::Shard::Publish::Group`
//!   transaction covering the `Upstream`, `Interface` and `Runtime` shards,
//!   with nested per-side shard publishes joining that transaction and
//!   deferring their seals so each touched shard is sealed once. The pure
//!   side-pass derivations run concurrently before the transaction opens; any
//!   side-pass failure rolls back every batched row and shard manifest and
//!   fails the verb, after all passes have run and reported. Contribution
//!   projections (`ConfigurationModel`/`Projection`) run after the batch
//!   commits from the stored contribution value.
//! - `MUST` cache each side-pass derivation by semantic input digest and
//!   current output family/file digests through the shared
//!   `Hosted::Stage::Cache` (`Fact::SidePassCache`): an unchanged side pass
//!   skips both derivation and publish, while changed/missing inputs or outputs
//!   recompute and re-record; ExtensionCatalog caches its contribution surfaces
//!   object. After a committed batch, bounded collection prunes removed-kind,
//!   corrupt, stale-input/output and stale owner/schema markers and
//!   unreferenced cached objects without touching unrelated stage-cache
//!   namespaces; the batched side-pass transaction and shard atomicity are
//!   preserved for the derivations that run. The typed side-pass cache summary
//!   (`hits/misses/derived/published/pruned`) is recorded for
//!   `Maintain::Performance::Metrics` and printed as `side_pass_cache	...`; a
//!   whole-stage Fact cache hit records and prints the zero summary because no
//!   side-pass probe ran; store shard migration/compaction that preserves table
//!   rows keeps hits, row or shard-schema changes invalidate through output
//!   digests and `Configuration_Digest`, and `SidePassCache::Invalidate` is the
//!   explicit hook.
//! - `MUST` wrap the scan and publish in the shared `Hosted::Stage::Cache`
//!   through `Fact::Stage`: the semantic identity is the scan cache version,
//!   manifest generator/version, upstream source tree digest, every declared
//!   side-pass input digest, the serialized `FactKind` rows and the stage
//!   configuration (never a binary size or modification time), and the recorded
//!   `fact:Rest.Fact#Output` virtual identity row is verified against the
//!   committed `FactSnapshot`, `FactScan` and sealed store-table digest
//!   metadata. A hit prints the cache diagnostic and returns without scanning
//!   or publishing; a miss runs the body, commits and records the new state.
//! - Prints the scan counters (`scan\t...`), the side-pass cache summary
//!   (`side_pass_cache\t...`), the scan wall time (`scan_total\t...`) and the
//!   publish/commit wall times (`publish\t...`) as diagnostics; none of them is
//!   part of the committed snapshot.
//! - Refuses a scan error or any failed required fact pass (mechanism:
//!   `anyhow::Result`; required passes go through `Record::Require`, every
//!   failure is collected, and the verb returns an error after the remaining
//!   passes run); non-fatal store-table writes are reported through `Record`
//!   (`not written: {why}` on failure), and reducer errors are printed rather
//!   than returned.
//!
//! ## Limits
//!
//! - It also writes the remaining store tables (`mined`, `surfaces`) and runs
//!   the `Position::Derive`, `S2::Reflow` and `Key::Collect` reducers; their
//!   failures are printed to stderr and do not fail the verb. `extensions` and
//!   `require` are part of the required batched side-pass transaction.
//! - Every scanned fact table (`services`, `consumers`, `channels`, `schemas`,
//!   `proxies`, `conditions`, `commands`, `keybindings`, `extensionpoints`,
//!   `menus`, `statefamilies`, `events`, `surfaces`, `mined`) is published as
//!   typed rows into the shared `Knowledge.redb` store by `FactTable::Mine` and
//!   `FactTable::Product`; no store-backed scanned table is written as JSON.
//!   `promptLocations`, `constants`, `routeShell`, `lifecyclePhase`,
//!   `effectClaims`, `tauriConfig`, `contributions` and `packages` are
//!   published as typed `Store::Upstream` rows in the same pass, together with
//!   the `vscode-*` side-pass facts, the `VSCodeProcessModel` process-model
//!   rows and the scan coverage (`FactScan` row); the fact snapshot lives in
//!   the typed `FactSnapshot` row and no staged `Generated/Fact` JSON table is
//!   written.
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
//! - It derives the upstream VS Code and Land runtime process-model rows
//!   (`Store::Upstream::VSCodeProcessModel`) by scanning the pinned upstream
//!   process-host modules and bootstrap imports plus the Land runtime process
//!   descriptor call sites, as its own cached side pass (`vscodeProcessModel`)
//!   that publishes `VSCodeProcessModel` rows into `Target/Knowledge.redb`.
//! - It derives `Require` rows from `Require/Binaries.json` and
//!   `Require/Packages.json` under the Land root and writes the `Require` table
//!   so `Require_Current` compares against fresh input.
//! - It reads promoted `FactKind` rows from the store; it does not write them.

pub mod FactTable;

pub mod SidePass;

pub mod SidePassCache;

pub mod Stage;

/// Run `facts`: one scan of the pinned source, writing the fact tables.
pub fn Fn() -> anyhow::Result<()> {
	let Store = super::super::Service::Store::Path();

	let Land_Root = crate::Fact::Manifest::Land_Root();

	let Stage_Decision =
		crate::CLI::Run::Inspect::Fact::Stage::Probe(&Land_Root);

	if let crate::CLI::Run::Inspect::Fact::Stage::Decision::Hit {
		Input_Digest,

		Output_Digest,
	} = &Stage_Decision
	{
		println!(
			"facts: stage cache hit (input {Input_Digest}, output {Output_Digest})"
		);

		println!("scan\tstage_cache=hit");

		println!("scan_total\tms=0");

		println!("matched\t");

		// A whole-stage hit skips every side-pass probe; record a fresh zero
		// summary so Performance never reports a stale earlier side-pass run.
		let SidePass_Summary = SidePassCache::Record_Stage_Hit();

		println!("side_pass_cache\t{}", SidePass_Summary.Line());

		println!("publish\tpublish_ms=0 commit_ms=0");

		println!(
			"facts committed: Target/Knowledge.redb (FactSnapshot/FactScan rows)"
		);

		// A whole-stage hit skips the fact body; refresh the effect-claim
		// parity/provenance snapshot row from the committed facts so a missing
		// or stale snapshot never survives a cached fact run.
		Record::Plain::Fn(
			"effect-claim-snapshot",
			crate::Fact::Upstream::EffectClaimPolicy::Snapshot::Record_Current(
				std::path::Path::new(&Store),
				&Land_Root,
			)
			.map(|_| 1usize),
		);

		return Ok(());
	}

	if let crate::CLI::Run::Inspect::Fact::Stage::Decision::Miss {
		Cache,

		Why,
		..
	} = &Stage_Decision
	{
		println!(
			"facts: stage cache miss ({} / {})",
			Cache.As_Str(),
			Why.As_Str()
		);
	}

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

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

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

	// Semantic per-derivation side-pass cache: compute each side pass's input
	// digest concurrently, probe the shared stage cache against the current
	// output table/file digests from one store snapshot, and skip derivation
	// plus publish for unchanged kinds. The snapshot is dropped before the
	// single-writer side-pass transaction opens.
	let SidePass_Manager = Hosted::Stage::Cache::Manager_Of(&Land_Root);

	let SidePass_Kinds = SidePassCache::Kind::All();

	let SidePass_Inputs: Vec<(SidePassCache::Kind, String)> = SidePass_Kinds
		.as_slice()
		.par_iter()
		.map(|Kind| (*Kind, Kind.Input_Digest(&Land_Root)))
		.collect();

	let SidePass_Outputs =
		Store::Foundation::Family::Snapshot::Fn(std::path::Path::new(&Store))
			.ok();

	let SidePass_Decisions: Vec<(
		SidePassCache::Kind,
		SidePassCache::Decision,
	)> = SidePass_Inputs
		.iter()
		.map(|(Kind, Input)| {
			(
				*Kind,
				SidePassCache::Probe(
					&SidePass_Manager,
					&Land_Root,
					*Kind,
					Input,
					SidePass_Outputs.as_ref(),
				),
			)
		})
		.collect();

	drop(SidePass_Outputs);

	let SidePass_Hit = |Kind: SidePassCache::Kind| -> bool {
		SidePass_Decisions
			.iter()
			.any(|(Each, Decision)| *Each == Kind && Decision.Is_Hit())
	};

	let Catalog_Outputs = SidePass_Decisions
		.iter()
		.find(|(Each, _)| *Each == SidePassCache::Kind::ExtensionCatalog)
		.map(|(_, Decision)| Decision.Outputs().to_vec())
		.unwrap_or_default();

	let RouteShell_Hit = SidePass_Hit(SidePassCache::Kind::RouteShell);

	let LifecyclePhase_Hit = SidePass_Hit(SidePassCache::Kind::LifecyclePhase);

	let EffectClaims_Hit = SidePass_Hit(SidePassCache::Kind::EffectClaims);

	let TauriConfig_Hit = SidePass_Hit(SidePassCache::Kind::TauriConfig);

	let Contribution_Hit = SidePass_Hit(SidePassCache::Kind::Contribution);

	let Catalog_Hit = SidePass_Hit(SidePassCache::Kind::ExtensionCatalog);

	let Require_Hit = SidePass_Hit(SidePassCache::Kind::Require);

	let VSCodeSchema_Hit = SidePass_Hit(SidePassCache::Kind::VSCodeSchema);

	let VSCodeProcessModel_Hit =
		SidePass_Hit(SidePassCache::Kind::VSCodeProcessModel);

	let FeatureArea_Hit = SidePass_Hit(SidePassCache::Kind::FeatureArea);

	// Required generated-fact failures are collected so every pass still runs
	// and reports, then the verb returns an error naming each failed pass.
	let mut Failures: Vec<String> = Vec::new();

	// The side passes below reflect independent upstream files into store
	// rows. Their derivations are pure reads (no store writes), so they run
	// concurrently on the shared rayon pool; every side-pass write then joins
	// one batched shard-group transaction below.
	let Require_Root = std::path::Path::new(&Store)
		.parent()
		.and_then(std::path::Path::parent)
		.map(std::path::Path::to_path_buf)
		.unwrap_or_else(|| std::path::PathBuf::from("."));

	let (
		RouteShell_Derived,
		(
			LifecyclePhase_Derived,
			(
				EffectClaims_Derived,
				(
					TauriConfig_Derived,
					(
						Contribution_Derived,
						(
							Catalog_Derived,
							(Require_Derived, VSCodeSchema_Derived),
						),
					),
				),
			),
		),
	) = rayon::join(
		|| {
			if RouteShell_Hit {
				None
			} else {
				Some(crate::Fact::Upstream::RouteShell::Fn::Fn())
			}
		},
		|| {
			rayon::join(
				|| {
					if LifecyclePhase_Hit {
						None
					} else {
						Some(crate::Fact::Upstream::LifecyclePhase::Fn(
							std::path::Path::new(
								"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/lifecycle/common/lifecycle.ts",
							),
						))
					}
				},
				|| {
					rayon::join(
						|| {
							if EffectClaims_Hit {
								None
							} else {
								Some(
									crate::Fact::Upstream::EffectClaims::Fn::Fn(
										std::path::Path::new(
											"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
										),
										std::path::Path::new(
											"../Common/Configuration/Source/Workbench/IPC/Channel.rs",
										),
									),
								)
							}
						},
						|| {
							rayon::join(
								|| {
									if TauriConfig_Hit {
										None
									} else {
										Some(crate::Fact::Upstream::TauriConfig::Fn(
											std::path::Path::new(
												"../Mountain/tauri.conf.json",
											),
										))
									}
								},
								|| {
									rayon::join(
										|| {
											if Contribution_Hit {
												None
											} else {
												Some(crate::Fact::Upstream::Contribution::Fn::Fn(
													&crate::Fact::Upstream::Identity::Resolve_Path(
														&crate::Fact::Manifest::Land_Root(),
													),
												))
											}
										},
										|| {
											rayon::join(
												|| {
													if Catalog_Hit {
														None
													} else {
														Some(crate::Extension::Catalog::Fn::Fn(
															&crate::Layout::Default::Fn::Fn(),
														))
													}
												},
												|| {
													rayon::join(
														|| {
															if Require_Hit {
																None
															} else {
																Some(Store::Runtime::Require::Derive(
																	&Require_Root,
																))
															}
														},
														|| {
															if VSCodeSchema_Hit
															{
																None
															} else {
																Some(crate::Fact::Upstream::VSCodeSchema::Fn::Derive())
															}
														},
													)
												},
											)
										},
									)
								},
							)
						},
					)
				},
			)
		},
	);

	// One batched single-writer transaction publishes every required side-pass
	// row table and seals the touched shards once; nested per-side shard
	// publishes join the transaction and defer their seals to the group. The
	// pure derivations above ran concurrently before the transaction opened.
	let Path = std::path::Path::new(&Store);

	let Shards = [
		Store::Shard::Enum::StoreShardEnum::Upstream,
		Store::Shard::Enum::StoreShardEnum::Interface,
		Store::Shard::Enum::StoreShardEnum::Runtime,
	];

	let Catalog_Cached = if Catalog_Hit {
		SidePassCache::Cached_Surfaces(&SidePass_Manager, &Catalog_Outputs)
	} else {
		None
	};

	// A concurrent collection could remove the cached surfaces object after the
	// probe; re-derive locally instead of publishing an empty surface set.
	let Catalog_Recomputed = Catalog_Hit && Catalog_Cached.is_none();

	let Catalog_Hit = Catalog_Hit && !Catalog_Recomputed;

	let mut Catalog_Derived = Catalog_Derived;

	if Catalog_Recomputed {
		Catalog_Derived = Some(crate::Extension::Catalog::Fn::Fn(
			&crate::Layout::Default::Fn::Fn(),
		));
	}

	let Catalog_Surfaces: Vec<Store::Inventory::Surface::Type> = Catalog_Cached
		.or_else(|| Catalog_Derived.as_ref().map(|Each| Each.Surfaces.clone()))
		.unwrap_or_default();

	let mut Passes: Vec<SidePass::Pass<'_>> = Vec::new();

	Passes.push(SidePass::Pass::New("facts-tree", || {
		FactTable::Tree::Fn(Path, &Outcome)
	}));

	if !RouteShell_Hit {
		Passes.push(SidePass::Pass::New("routeShell", || {
			RouteShell_Derived
				.as_ref()
				.expect("route shell derived")
				.as_ref()
				.map_err(|Why| Why.clone())
				.and_then(|Rows| {
					crate::Fact::Upstream::RouteShell::Write::Fn(Path, Rows)
				})
		}));
	}

	if !LifecyclePhase_Hit {
		Passes.push(SidePass::Pass::New("lifecyclePhase", || {
			LifecyclePhase_Derived
				.as_ref()
				.expect("lifecycle phase derived")
				.as_ref()
				.map_err(|Why| Why.clone())
				.and_then(|Rows| {
					crate::Fact::Upstream::LifecyclePhase::Write::Fn(Path, Rows)
				})
		}));
	}

	if !EffectClaims_Hit {
		Passes.push(SidePass::Pass::New("effectClaims", || {
			EffectClaims_Derived
				.as_ref()
				.expect("effect claims derived")
				.as_ref()
				.map_err(|Why| Why.clone())
				.and_then(|Rows| {
					crate::Fact::Upstream::EffectClaims::Contract::Write::Fn(
						Path, Rows,
					)
				})
		}));
	}

	if !TauriConfig_Hit {
		Passes.push(SidePass::Pass::New("tauriConfig", || {
			TauriConfig_Derived
				.as_ref()
				.expect("tauri config derived")
				.as_ref()
				.map_err(|Why| Why.clone())
				.and_then(|Rows| {
					crate::Fact::Upstream::TauriConfig::Write::Fn(Path, Rows)
				})
		}));
	}

	if !Contribution_Hit {
		Passes.push(SidePass::Pass::New("contributions", || {
			Contribution_Derived
				.as_ref()
				.expect("contribution derived")
				.as_ref()
				.map_err(|Why| Why.clone())
				.and_then(|Rows| {
					crate::Fact::Upstream::Contribution::Write::Fn(Path, Rows)
				})
		}));
	}

	if !Catalog_Hit {
		Passes.push(SidePass::Pass::New("extensions", || {
			crate::Extension::Catalog::Write::Fn(
				Path,
				Catalog_Derived.as_ref().expect("catalog derived"),
			)
		}));
	}

	if !Require_Hit {
		Passes.push(SidePass::Pass::New("require", || {
			match Require_Derived.as_ref().expect("require derived") {
				Ok(Rows) => Store::Runtime::Require::Write(Path, Rows),

				Err(Why) => Err(Why.clone()),
			}
		}));
	}

	if !VSCodeSchema_Hit {
		Passes.push(SidePass::Pass::New("vscodeSchema", || {
			VSCodeSchema_Derived
				.as_ref()
				.expect("vscode schema derived")
				.as_ref()
				.map_err(|Why| Why.clone())
				.and_then(|Prepared| {
					crate::Fact::Upstream::VSCodeSchema::Fn::Publish(
						Path, Prepared,
					)
				})
		}));
	}

	if !VSCodeProcessModel_Hit {
		Passes.push(SidePass::Pass::New("vscodeProcessModel", || {
			crate::Fact::Upstream::VSCodeProcessModel::Publish(Path, &Land_Root)
		}));
	}

	// FeatureArea joins the contribution rows (extension manifests and the
	// workbench module graph) and the dts surface rows published earlier in
	// this same batched transaction, so its pass runs after them.
	if !FeatureArea_Hit {
		Passes.push(SidePass::Pass::New("featureArea", || {
			crate::Fact::Upstream::FeatureArea::Write::Publish(Path, &Land_Root)
		}));
	}

	let Batch = SidePass::Publish(Path, &Shards, &mut Passes);

	drop(Passes);

	let crate::CLI::Run::Inspect::Fact::SidePass::Outcome {
		Results,

		Committed,

		Error,
	} = Batch;

	let SidePass_Published = if Committed {
		Results
			.iter()
			.filter(|(Name, Result)| *Name != "facts-tree" && Result.is_ok())
			.count() as u64
	} else {
		0
	};

	let mut SidePass_Pruned = 0u64;

	let mut Any_Pass_Failed = false;

	for (Name, Result) in Results {
		match Result {
			Ok(Count) if Committed => {
				let _ = Record::Require::Fn(Name, Ok(Count));
			},

			Ok(Count) => {
				println!("{Name}\t{Count} record(s) rolled back");
			},

			Err(Why) => {
				Any_Pass_Failed = true;

				if let Err(Failure) = Record::Require::Fn(Name, Err(Why)) {
					Failures.push(Failure);
				}
			},
		}
	}

	if !Committed && !Any_Pass_Failed {
		if let Some(Why) = Error {
			Failures.push(format!("side-pass batch: {Why}"));
		}
	}

	// Record the semantic output digest for every side-pass derivation that ran
	// and committed; hit derivations keep their existing marker untouched.
	if Committed {
		let Record_Snapshot =
			Store::Foundation::Family::Snapshot::Fn(Path).ok();

		for (Kind, Input) in &SidePass_Inputs {
			if SidePass_Hit(*Kind)
				&& !(Catalog_Recomputed
					&& *Kind == SidePassCache::Kind::ExtensionCatalog)
			{
				continue;
			}

			let Surfaces = if *Kind == SidePassCache::Kind::ExtensionCatalog {
				Some(Catalog_Surfaces.as_slice())
			} else {
				None
			};

			let _ = SidePassCache::Record(
				&SidePass_Manager,
				&Land_Root,
				*Kind,
				Input,
				Record_Snapshot.as_ref(),
				Surfaces,
			);
		}

		let Pruned = SidePassCache::Prune(
			&SidePass_Manager,
			&Land_Root,
			&SidePass_Inputs,
			Record_Snapshot.as_ref(),
		);

		SidePass_Pruned = Pruned.Pruned;

		drop(Record_Snapshot);
	}

	// One typed diagnostic line and process-local snapshot for Performance:
	// hits/misses are cache decisions, derived counts executed derivations,
	// published counts side-pass kinds committed in the batch, and pruned
	// counts stale markers/objects/temps removed by bounded collection.
	let SidePass_Hits = SidePass_Decisions
		.iter()
		.filter(|(_, Decision)| Decision.Is_Hit())
		.count() as u64;

	let SidePass_Derived = [
		RouteShell_Derived.is_some(),
		LifecyclePhase_Derived.is_some(),
		EffectClaims_Derived.is_some(),
		TauriConfig_Derived.is_some(),
		Contribution_Derived.is_some(),
		Catalog_Derived.is_some(),
		Require_Derived.is_some(),
		VSCodeSchema_Derived.is_some(),
	]
	.iter()
	.filter(|Derived| **Derived)
	.count() as u64
		+ if VSCodeProcessModel_Hit { 0 } else { 1 }
		+ if FeatureArea_Hit { 0 } else { 1 };

	let SidePass_Summary = SidePassCache::Summary {
		Hits: SidePass_Hits,

		Misses: SidePass_Decisions.len() as u64 - SidePass_Hits,

		Derived: SidePass_Derived,

		Published: SidePass_Published,

		Pruned: SidePass_Pruned,
	};

	SidePassCache::Shared().Record(&SidePass_Summary);

	println!("side_pass_cache\t{}", SidePass_Summary.Line());

	// The typed store rows are the canonical stored form. Derive both
	// contribution projections from the value read back from the store after
	// the batched transaction commits (or when the contribution rows were a
	// verified cache hit), so this writer and the `Facts::Check` validator
	// derive from one input instead of the raw scan object.
	if Contribution_Hit || Committed {
		let Projections = (|| -> Result<(), String> {
			let Stored = Store::Upstream::Contribution::Value(Path)?;

			crate::Fact::Upstream::Contribution::ConfigurationModel::Write(
				std::path::Path::new("../Mountain/Configuration/Generated"),
				Path,
				&Stored,
			)?;

			crate::Fact::Upstream::Contribution::Projection::Store::Write::Fn(
				std::path::Path::new("../Mountain/Configuration/Generated"),
				std::path::Path::new("../Sky/Source/Generated"),
				Path,
				&Stored,
			)?;

			Ok(())
		})();

		if let Err(Why) = Projections {
			if let Err(Failure) = Record::Require::Fn("contributions", Err(Why))
			{
				Failures.push(Failure);
			}
		}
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

	// The manifest contributions join the surface inventory written by the
	// product pass: merge by id so neither table replaces the other.
	{
		let Path = std::path::Path::new(&Store);

		let mut All = R!(Store::Inventory::Surface::Read(Path) |> Default);

		All.extend(Catalog_Surfaces.clone());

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

	// The committed FactSnapshot now carries the fresh upstream Version/Digest;
	// record the effect-claim parity/provenance row over the committed claim,
	// protocol/API and channel facts.
	Record::Plain::Fn(
		"effect-claim-snapshot",
		crate::Fact::Upstream::EffectClaimPolicy::Snapshot::Record_Current(
			std::path::Path::new(&Store),
			&Land_Root,
		)
		.map(|_| 1usize),
	);

	let Stage_Recorded =
		crate::CLI::Run::Inspect::Fact::Stage::Record(&Land_Root);

	println!("stage_cache\trecorded={Stage_Recorded}");

	println!(
		"facts committed: Target/Knowledge.redb (FactSnapshot/FactScan rows)"
	);

	// Fact publish and the contribution projections may have replaced generated
	// files; bound the shared collector scan cache after the fact pass.
	let _ = Hosted::Scan::Cache::Collect_After_Write(&Land_Root);

	Ok(())
}

use rayon::prelude::*;

use super::super::Service::Record;
