//! # Fact::Scan::Run::With: derive all facts with the given kinds
//!
//! ## Contract
//!
//! - `Fn(<Paths>, <Kinds>) -> anyhow::Result<Outcome::ScanOutcomeRow>`: derives every
//!   fact from one walk with the given declared kinds plus any promoted from
//!   the store, using the cache settings resolved from the environment (the
//!   per-file cache is on by default; a false `LAND_FACT_CACHE` disables it,
//!   and a cold cache still performs the full scan and collect).
//! - `Configured(<Paths>, <Kinds>, <CacheConfig>)`: the same walk with an
//!   explicit cache configuration (tests and embedders); the outcome's `Stats`
//!   carries the typed counters and phase timings. When the cache is enabled it
//!   opens one typed sharded redb cache session
//!   (`Store::Cache::FactScan::Shard::Session`) for the whole scan: a legacy `<Directory>/records.redb` database
//!   is adopted into its source-group shards, parallel workers share the
//!   per-shard writer handles, reads route by `(Relative, Key)` and writes by
//!   `Record.Relative`, and the scan flushes and prunes each shard on the same
//!   held session. When another writer holds a shard, that shard falls back to a
//!   read-only advisory session while the other shards stay writable; when no
//!   shard is writable the writer fallback is counted once in `Cache_Errors`
//!   with `Cache_Read_Only` set, warm records are still reused and writes/prune
//!   are skipped.
//! - `Configured_With_Clock(<Paths>, <Kinds>, <CacheConfig>, <Clock>)`: the
//!   same walk whose phase timings and cache prune read the injected
//!   `Hosted::Time::Clock` monotonic uptime.
//! - `MUST` skip unchanged files without reading, hashing or reparsing them:
//!   the path-keyed per-file index record (trusted metadata `Stamp`: size,
//!   mtime, change/ctime, creation, file id, volume, attributes; content hash,
//!   needs-symbols flag, coverage summary) is matched field for field against
//!   the candidate's trusted stamp, then the content-addressed contribution and
//!   symbol records for that hash are reused directly. A stamp mismatch or an
//!   untrusted stamp reads and hashes the file once; an unchanged hash reuses
//!   the content-addressed records and refreshes only the index entry, a
//!   changed hash re-collects that file and updates its index entry.
//! - `MUST` read each candidate file's text at most once and hash that text
//!   once when it is read, sharing both the text and the digest between the
//!   symbol pre-pass, the per-file collector and the cache key; a matching
//!   index entry carries the digest until a cached record misses and the text
//!   is read on demand.
//! - `MUST` merge per-file results in walk order, so the record lists keep the
//!   order a sequential pass produced regardless of worker count or cache hits.
//! - `MUST` merge the per-file enum/const table in walk order, with later files
//!   winning and const pairs overriding enum pairs, through
//!   `Hosted::Remap::GroupByKey::Fn` with `CollisionPolicy::LastWinsSequential`
//!   (mechanism: `NeverCombine`).
//! - `MUST` detect removals and renames through the compact indexed-path
//!   manifest: a path in the previous manifest that is no longer a candidate
//!   has its index record removed through the held session (`Removed`); a
//!   removed path's content hash that reappears at a new candidate path is
//!   counted as a rename (`Renamed`) and its path-bearing rows are re-collected
//!   under the new path. The manifest is rewritten only when the indexed path
//!   set changes (identical bytes are a no-op).
//! - `MUST` treat the index, manifest, contribution and symbol records as
//!   advisory: a missing, corrupt, foreign or stale record is a miss that falls
//!   back to reading/collecting and heals the record; a failed cache open,
//!   read, write or removal is counted and never fails the scan.
//! - `MUST` reclaim freed cache pages after the post-scan prune per shard: when
//!   a shard removed records (stale-generation eviction, byte budget or grouped
//!   per-shard GC) or the total size of the shard databases exceeds twice
//!   `Max_Bytes` (legacy bloat), drop the writable session and schedule
//!   compaction through `Cache::Store::Compact`, which calls the shared
//!   scheduler per shard (`Derived::Compact::Schedule::Fn`) with the shard's
//!   own path and label, applies the reclaimable-bytes, free-page ratio and
//!   write-amplification thresholds, skips no-op compactions, keeps freed pages
//!   in-file for redb reuse below the thresholds and records the why-compacted
//!   verdict per shard; a warm scan inside redb's steady-state envelope (a
//!   compacted cache settles near 1.5x the record-byte budget because leaf
//!   pairs larger than one page are rounded to power-of-two buddy blocks) does
//!   not call the scheduler. A compaction failure is counted in `Cache_Errors`
//!   and never fails the scan. A read-only advisory session never compacts.
//! - `MUST NOT` write anything except optional cache records in the configured
//!   Store-owned cache database; the fact tree is written by the caller from
//!   the returned outcome.
//!
//! ## Limits
//!
//! - A contribution record is keyed by the content SHA-256, the relative path,
//!   the semantic version (`Schema|Collector_Version|Codec_Version`), the kinds
//!   digest and the merged enum/const digest; a change to any of them misses
//!   the affected records. The semantic version changes only with extraction,
//!   schema or payload codec changes, never with the running executable's
//!   size/mtime or package version, so rebuilding `Rest` keeps warm records.
//!   Editing a file whose enum/const pairs change therefore re-collects every
//!   file (the table digest changed), while editing any other file re-collects
//!   only that file.
//! - The index fast path trusts the filesystem's metadata change signals
//!   through `Hosted::Derivation::Incremental::Stamp` (Unix ctime/inode/device;
//!   Windows change time/NTFS file index/volume/creation/attributes; other
//!   platforms untrusted). A content change that keeps every stamp field equal
//!   (or a writer able to forge every exposed metadata field) is not detected
//!   until a cached record is missing or corrupt and the text is read. An
//!   untrusted stamp never matches: the scan reads and hashes the file, reuses
//!   content-addressed records when the hash matches and refreshes the index.
//!   The index entry stores the content hash in the record envelope and the
//!   parsed fact rows stay in the content-addressed contribution record (no
//!   duplicate payload).
//! - Removing or renaming a path drops its index entry and manifest path; the
//!   old path's content-addressed contribution and symbol records are reclaimed
//!   by GC when pruning is enabled (another path cannot address them because
//!   their keys carry the old relative path) and otherwise by the bounded prune.
//! - The symbol pre-pass is cached per file by content SHA-256, relative path
//!   and collector version; a file that mentions both `enum ` and a quoted
//!   `const ` is parsed once here instead of twice. A matching index entry
//!   whose needs-symbols flag is false skips the pre-pass without a cache read.
//! - Concurrency is bounded by the rayon pool: the process-wide pool by
//!   default, or a per-scan pool of `LAND_FACT_SCAN_THREADS` (clamped `1..=64`)
//!   workers. The read/hash, symbol pre-pass and collect phases each fan out
//!   over the candidate files on that one pool.

/// Derive all facts from one walk with the given fact kinds: the declared
/// kinds plus any promoted from the store, using the environment's cache
/// settings.
pub fn Fn(
	Paths:&Layout::RestLayoutRow,

	Kinds:&[Store::Knowledge::FactKind::Type],
) -> anyhow::Result<super::super::Outcome::ScanOutcomeRow> {

	Configured(Paths, Kinds, &Cache::Config::From_Env::Fn())
}

/// Derive all facts from one walk with an explicit cache configuration.
pub fn Configured(
	Paths:&Layout::RestLayoutRow,

	Kinds:&[Store::Knowledge::FactKind::Type],

	Cache_Config:&Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> anyhow::Result<super::super::Outcome::ScanOutcomeRow> {

	let Clock = Hosted::Time::System_Clock::New();

	Configured_With_Clock(Paths, Kinds, Cache_Config, &Clock)
}

/// Derive all facts from one walk with an explicit cache configuration and an
/// injected monotonic clock for phase timings.
pub fn Configured_With_Clock(
	Paths:&Layout::RestLayoutRow,

	Kinds:&[Store::Knowledge::FactKind::Type],

	Cache_Config:&Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Clock:&dyn Hosted::Time::Clock,
) -> anyhow::Result<super::super::Outcome::ScanOutcomeRow> {

	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	// Collect the candidate files first, in walk order; each file is then
	// checked against its per-file index entry, read and hashed only when the
	// index misses, and the read, digest, parse and collectors of each file run
	// on rayon's work-stealing pool. The per-file results are merged below in
	// walk order, so the record lists keep the order a sequential pass
	// produced.
	let Candidate_Paths = super::super::File::Fn::Fn(&Root);

	let Kinds_Digest =
		if Cache_Config.Enabled { Cache::Key::Kinds::Fn(Kinds) } else { None };

	let Cache_Enabled = Cache_Config.Enabled
		&& !Cache_Config.Directory.as_os_str().is_empty()

		&& Kinds_Digest.is_some();

	// One held sharded session for the whole scan: parallel workers share it,
	// writes route by `Relative` to the source-group shard and buffer in
	// bounded batches, and redb allows concurrent readers. A per-shard writer
	// refusal falls back to that shard's read-only advisory session (counted
	// once when no shard is writable, warm records still reused); a failed open
	// with no usable shard is counted and the scan continues uncached.
	let mut Cache_Open_Errors = 0usize;

	let mut Cache_Read_Only = false;

	let Cache_Session = if Cache_Enabled {
		match Cache::Store::Open::Fn(Cache_Config) {
			Ok(Session) => {
				if Session.as_ref().is_some_and(|Each| !Each.Is_Writable()) {
					Cache_Open_Errors += 1;

					Cache_Read_Only = true;
				}

				Session
			},

			Err(_) => {
				Cache_Open_Errors += 1;

				None
			},
		}
	} else {
		None
	};

	let Session = Cache_Session.as_ref();

	let Threads = Cache_Config.Threads;

	let Garbage_Shards:std::sync::Mutex<BBTreeSet<Shard::FactScanShard>> =
		std::sync::Mutex::new(BBTreeSet::new());

	let mut Outcome = Parallel::Run(Threads, || {
		let mut Stats = Stats::FactScanStatsRow::default();

		Stats.Files = Candidate_Paths.len();

		Stats.Cache_Enabled = Cache_Enabled;

		Stats.Cache_Read_Only = Cache_Read_Only;

		Stats.Threads = Parallel::Threads(Threads);

		let Kinds_Digest = Kinds_Digest.as_deref().unwrap_or("");

		// Phase 0: the previous indexed-path manifest tells which paths were
		// indexed last time, so paths that left the walk are detected and
		// removed through the held session; a removed path's content hash is
		// kept for rename detection.
		let Previous_Paths:Vec<String> = if Cache_Enabled {
			Session
				.and_then(|Session| {
					let Key =
						Cache::Key::Index_Manifest::Fn(&Cache_Config.Version);

					Cache::Store::Read::Fn(Session, "", &Key).and_then(|Record| {
						Cache::Record::Into_Index_Manifest(
							Record,

							&Key,

							&Cache_Config.Version,
						)
					})
				})
				.unwrap_or_default()
		} else {
			Vec::new()
		};

		let Candidate_Relatives:BBTreeSet<String> = Candidate_Paths
			.iter()
			.map(|(_, Relative)| Relative.clone())
			.collect();

		let Removed_Paths:Vec<String> = Previous_Paths
			.iter()
			.filter(|Each| !Candidate_Relatives.contains(Each.as_str()))
			.cloned()
			.collect();

		let Removed_Entries:Vec<(String, String)> = if Cache_Enabled {
			Removed_Paths
				.par_iter()
				.filter_map(|Relative| {
					let Session = Session?;

					let Key =
						Cache::Key::Index::Fn(&Cache_Config.Version, Relative);

					let (_, Content) =
						Cache::Store::Read::Fn(Session, Relative, &Key)
							.and_then(|Record| {
								Cache::Record::Into_Index(
									Record,

									&Key,

									&Cache_Config.Version,

									Relative,
								)
							})?;

					Some((Relative.clone(), Content))
				})
				.collect()
		} else {
			Vec::new()
		};

		if let Some(Session) = Session {
			for Relative in &Removed_Paths {
				let Key =
					Cache::Key::Index::Fn(&Cache_Config.Version, Relative);

				match Cache::Store::Remove::Fn(Session, Relative, &Key) {
					Ok(true) => Stats.Removed += 1,

					Ok(false) => {},

					Err(_) => Stats.Cache_Errors += 1,
				}
			}
		}

		// Phase 1: read every candidate once and hash that text once, except
		// for files whose per-file index entry matches the candidate metadata:
		// those carry the indexed content digest and no text is read. A read
		// failure stays as `None` and is counted as `Skipped` by the collector.
		let Read_Started = Clock.Uptime();

		let mut Sources:Vec<Source> = Candidate_Paths
			.into_par_iter()
			.map(|(Path, Relative):(std::path::PathBuf, String)| {
				let Stamp =
					Hosted::Derivation::Incremental::Stamp::Read(&Path).ok();

				let Trusted = Stamp.as_ref().is_some_and(|Each| {
					Each.Is_File && Each.Trusted
				});

				let Indexed = if Cache_Enabled {
					Session.and_then(|Session| {
						let Key = Cache::Key::Index::Fn(
							&Cache_Config.Version,

							&Relative,
						);

						Cache::Store::Read::Fn(Session, &Relative, &Key)
							.and_then(|Record| {
								Cache::Record::Into_Index(
									Record,

									&Key,

									&Cache_Config.Version,

									&Relative,
								)
							},
						)
					})
				} else {
					None
				};

				let (Index, Content, Matched) = match Indexed {
					Some((Entry, Content)) => {
						let Matched = Trusted
							&& Entry.Trusted()

							&& Stamp.as_ref().is_some_and(|Current| {
								Entry.Stamp == *Current
							});

						(
							Some(Entry),

							if Matched { Some(Content) } else { None },

							Matched,
						)
					},

					None => (None, None, false),
				};

				let Indexed = Index.is_some();

				if Matched {
					let Bytes = Stamp
						.as_ref()
						.map(|Each| Each.Size)
						.unwrap_or(0);

					return Source {
						Path,
						Relative,
						Text:None,
						SHA:Content,
						Bytes,
						Stamp,
						Index,
						Index_Matched:true,
						Indexed,
						Read:false,
						Read_Failed:false,
					};
				}

				match std::fs::read_to_string(&Path) {
					Ok(Text) => {
						let Bytes = Text.len() as u64;

						let SHA = Hosted::Digest::Bytes::Fn(Text.as_bytes());

						Source {
							Path,
							Relative,
							Text:Some(Text),
							SHA:Some(SHA),
							Bytes,
							Stamp,
							Index,
							Index_Matched:false,
							Indexed,
							Read:true,
							Read_Failed:false,
						}
					},

					Err(_) => {
						Source {
							Path,
							Relative,
							Text:None,
							SHA:None,
							Bytes:0,
							Stamp,
							Index,
							Index_Matched:false,
							Indexed,
							Read:false,
							Read_Failed:true,
						}
					},
				}
			})
			.collect();

		Stats.Read_Ms = Clock.Uptime().saturating_sub(Read_Started).as_millis();

		// Phase 2: the cross-file key table (`Enum.Member -> value` plus the
		// all-caps string constants `NAME -> value`) is a pre-pass over the
		// already-read text. Each file's pairs are extracted (or reused from
		// the cache) in parallel, then merged here in walk order through
		// `Hosted::Remap::GroupByKey::Fn` with `LastWinsSequential`: all enum
		// pairs first, then all const pairs, each later file winning on the
		// same key, exactly as the sequential pre-pass merged them. An
		// index-matched file whose entry says it needs no symbols is skipped;
		// one that needs symbols reuses its symbol record by content hash and
		// reads its text only when that record is missing or corrupt.
		let Symbols_Started = Clock.Uptime();

		let Extracted:Vec<Symbols::ScanSymbols> = Sources
			.par_iter_mut()
			.map(|Each| {
				if Each.Text.is_none()

					&& Each.SHA.is_some()

					&& Each.Index_Matched
				{
					let Needs_Symbols = Each
						.Index
						.as_ref()
						.is_some_and(|Entry| Entry.Needs_Symbols);

					if !Needs_Symbols {
						return Symbols::ScanSymbols::default();
					}

					if let Some(Out) = Symbols::Extract::Read_Indexed(
						&Each.Relative,

						Each.SHA.as_deref().unwrap_or(""),

						Cache_Config,

						Session,
					) {
						return Out;
					}

					let _ = Each.Ensure_Text();
				}

				Symbols::Extract::Fn(
					&Each.Path,

					&Each.Relative,

					Each.Text.as_deref(),

					Each.SHA.as_deref(),

					Cache_Config,

					Session,
				)
			})
			.collect();

		let mut Enum_Entries:Vec<Hosted::Remap::Entry::Entry<String, String>> =
			Vec::new();

		for Each in &Extracted {
			if Each.Cached {
				Stats.Symbols_Cached += 1;
			}

			if Each.Parsed {
				Stats.Symbols_Parsed += 1;
			}

			if Each.Wrote {
				Stats.Cache_Writes += 1;
			}

			if Each.Error {
				Stats.Cache_Errors += 1;
			}

			for (Key, Value) in &Each.Enums {
				Enum_Entries.push(Hosted::Remap::Entry::Entry::New(
					Key.clone(),

					Value.clone(),
				));
			}
		}

		for Each in &Extracted {
			for (Key, Value) in &Each.Consts {
				Enum_Entries.push(Hosted::Remap::Entry::Entry::New(
					Key.clone(),

					Value.clone(),
				));
			}
		}

		let Enum_Table:bbtree::unsync::BBTreeMap<String, String> =
			Hosted::Remap::GroupByKey::Fn(
				Enum_Entries,

				&Hosted::Remap::KeepKey::KeepKey::<String>::New(),

				Hosted::Remap::CollisionPolicy::CollisionPolicy::<NeverCombine>::LastWinsSequential,
			)
			.expect("the enum table key projection is total")
			.into_iter()
			.collect();

		let Enums_Digest = if Cache_Enabled {
			Cache::Key::Enums::Fn(&Enum_Table)
		} else {
			String::new()
		};

		Stats.Symbols_Ms =
			Clock.Uptime().saturating_sub(Symbols_Started).as_millis();

		// Phase 3: collect each file. A cache hit returns the stored partial
		// without parsing; a miss runs every collector on the one parse and
		// stores the partial for the next run. An index-matched file reads its
		// text only when its contribution record misses, and a changed content
		// hash invalidates the index entry so the new record is written.
		let Collect_Started = Clock.Uptime();

		let Cached = AtomicUsize::new(0);

		let Parsed = AtomicUsize::new(0);

		let Bytes_Cached = AtomicU64::new(0);

		let Cache_Writes = AtomicUsize::new(0);

		let Cache_Errors = AtomicUsize::new(0);

		let Index_Updates = AtomicUsize::new(0);

		let Parts:Vec<super::super::Partial::ScanPartial> = Sources
			.par_iter_mut()
			.map(|Each| {
				let Hit = if let (Some(Session), Some(SHA)) =
					(Session, Each.SHA.as_deref())

				{
					let Key = Cache::Key::Contribution::Fn(
						&Cache_Config.Version,

						&Each.Relative,

						SHA,

						Kinds_Digest,

						&Enums_Digest,
					);

					Cache::Store::Read::Fn(Session, &Each.Relative, &Key)
						.and_then(|Record| {
							Cache::Record::Into_Contribution(
								Record,

								&Key,

								&Cache_Config.Version,

								&Each.Relative,

								SHA,

								Kinds_Digest,

								&Enums_Digest,
							)
						})
				} else {
					None
				};

				let Part = if let Some(Payload) = Hit {
					Cached.fetch_add(1, Ordering::Relaxed);

					Bytes_Cached.fetch_add(Each.Bytes, Ordering::Relaxed);

					Payload
				} else {
					let _ = Each.Ensure_Text();

					let Part = super::super::Collect::Fn(
						&Each.Path,

						&Each.Relative,

						Each.Text.as_deref(),

						Kinds,

						&Enum_Table,
					);

					Parsed.fetch_add(1, Ordering::Relaxed);

					if let (Some(Session), Some(SHA)) =
						(Session, Each.SHA.as_deref())

					{
						let Key = Cache::Key::Contribution::Fn(
							&Cache_Config.Version,

							&Each.Relative,

							SHA,

							Kinds_Digest,

							&Enums_Digest,
						);

						let Record = Cache::Record::Contribution(
							&Key,

							&Cache_Config.Version,

							&Each.Relative,

							SHA,

							Kinds_Digest,

							&Enums_Digest,

							Part.clone(),
						);

						match Cache::Store::Write::Fn(Session, &Record) {
							Ok(true) => {
								Cache_Writes.fetch_add(1, Ordering::Relaxed);
							},

							Ok(false) => {},

							Err(_) => {
								Cache_Errors.fetch_add(1, Ordering::Relaxed);
							},
						}
					}

					Part
				};

				// Persist the per-file index entry when the metadata or content
				// changed; a matching entry is already current.
				if let (Some(Session), Some(SHA), Some(Stamp)) = (
					Session,

					Each.SHA.as_deref(),

					Each.Stamp.as_ref(),
				)

				{
					if !Each.Index_Matched || Each.Index.is_none() {
						let Needs_Symbols = match Each.Text.as_deref() {
							Some(Text) => Symbols::Needs(Text),

							None => {
								Each.Index
									.as_ref()
									.is_some_and(|Entry| Entry.Needs_Symbols)
							},
						};

						let Entry = Cache::Index::Entry::Of_Partial(
							*Stamp,
							Needs_Symbols,

							&Part,
						);

						let Key = Cache::Key::Index::Fn(
							&Cache_Config.Version,

							&Each.Relative,
						);

						let Record = Cache::Record::Index(
							&Key,

							&Cache_Config.Version,

							&Each.Relative,

							SHA,

							Entry,
						);

						match Cache::Store::Write::Fn(Session, &Record) {
							Ok(Wrote) => {
								Each.Indexed = true;

								if Wrote {
									Index_Updates
										.fetch_add(1, Ordering::Relaxed);
								}
							},

							Err(_) => {
								Cache_Errors.fetch_add(1, Ordering::Relaxed);
							},
						}
					} else {
						Each.Indexed = true;
					}
				}

				Part
			})
			.collect();

		Stats.Collect_Ms =
			Clock.Uptime().saturating_sub(Collect_Started).as_millis();

		Stats.Cached = Cached.load(Ordering::Relaxed);

		Stats.Parsed = Parsed.load(Ordering::Relaxed);

		Stats.Bytes_Cached = Bytes_Cached.load(Ordering::Relaxed);

		Stats.Cache_Writes += Cache_Writes.load(Ordering::Relaxed);

		Stats.Cache_Errors += Cache_Errors.load(Ordering::Relaxed);

		Stats.Index_Updates = Index_Updates.load(Ordering::Relaxed);

		Stats.Bytes_Read = Sources
			.iter()
			.filter(|Each| Each.Read)
			.map(|Each| Each.Bytes)
			.sum();

		if Cache_Enabled && Session.is_some() {
			for Each in &Sources {
				if Each.Index_Matched && !Each.Read {
					Stats.Index_Hits += 1;
				} else {
					Stats.Index_Misses += 1;
				}
			}
		}

		// Rename detection: a removed path's content hash that reappears at a
		// candidate path that was not indexed last time is a rename; the new
		// path's rows are collected under its own path.
		if Cache_Enabled && !Removed_Entries.is_empty() {
			let Removed_Hashes:BBTreeSet<String> =
				Removed_Entries.into_iter().map(|(_, Hash)| Hash).collect();

			let Previous:BBTreeSet<String> =
				Previous_Paths.into_iter().collect();

			for Each in &Sources {
				if Previous.contains(Each.Relative.as_str()) {
					continue;
				}

				if let Some(SHA) = Each.SHA.as_deref() {
					if Removed_Hashes.contains(SHA) {
						Stats.Renamed += 1;
					}
				}
			}
		}

		// The indexed-path manifest is rewritten only when the indexed path set
		// changes (identical bytes are a no-op in the session).
		if Cache_Enabled {
			if let Some(Session) = Session {
				let Paths:Vec<String> = Sources
					.iter()
					.filter(|Each| Each.Indexed)
					.map(|Each| Each.Relative.clone())
					.collect();

				let Key = Cache::Key::Index_Manifest::Fn(&Cache_Config.Version);

				let Record = Cache::Record::Index_Manifest(
					&Key,

					&Cache_Config.Version,

					Paths,
				);

				match Cache::Store::Write::Fn(Session, &Record) {
					Ok(true) => Stats.Manifest_Writes += 1,

					Ok(false) => {},

					Err(_) => Stats.Cache_Errors += 1,
				}
			}
		}

		// Garbage collection: with pruning enabled (`Max_Bytes > 0`) drop
		// valid current-generation records no longer referenced by the scan's
		// indexed files (old content hashes, kinds/enum generations and
		// removed/renamed paths) in bounded write chunks. A candidate read
		// failure skips GC for this scan so a live record is never mistaken
		// for garbage; stale generations and the byte budget stay with Prune.
		if Cache_Enabled && Cache_Config.Max_Bytes > 0 && Session.is_some() {
			let mut Files:Vec<(Shard::FactScanShard, String, String, bool)> = Vec::new();

			let mut Complete = true;

			for Each in &Sources {
				if !Each.Indexed && Each.SHA.is_none() {
					continue;
				}

				let Some(SHA) = Each.SHA.as_deref() else {
					Complete = false;

					break;
				};

				let Needs_Symbols = match Each.Text.as_deref() {
					Some(Text) => Symbols::Needs(Text),

					None => Each
						.Index
						.as_ref()
						.is_some_and(|Entry| Entry.Needs_Symbols),
				};

				Files.push((
					Shard::Of::Relative(&Each.Relative),

					Each.Relative.clone(),

					SHA.to_string(),

					Needs_Symbols,
				));
			}

			if Complete {
				if let Some(Session) = Session {
					let Groups = Cache::Garbage_Collect::Reference::Grouped(
						&Cache_Config.Version,

						Files,

						Kinds_Digest,

						&Enums_Digest,
					);

					let mut Keep:BBTreeMap<Shard::FactScanShard, BBTreeSet<String>> =
						BBTreeMap::new();

					for (Shard, Each) in Groups {
						Keep.insert(Shard, Each.Keys().clone());
					}

					match Cache::Garbage_Collect::Collect_Grouped(
						Session,

						&Keep,

						0,
					) {
						Ok(Removed) => {
							Stats.Garbage_Collected =
								Removed.values().copied().sum();

							let mut Guard = Garbage_Shards
								.lock()
								.unwrap_or_else(|Each| Each.into_inner());

							for (Shard, Count) in Removed {
								if Count > 0 {
									Guard.insert(Shard);
								}
							}
						},

						Err(_) => Stats.Cache_Errors += 1,
					}
				}
			}
		}

		// Phase 4: fold the per-file results in walk order.
		let Merge_Started = Clock.Uptime();

		let mut Merged = super::super::Merge::Fn(Parts, Kinds);

		Stats.Merge_Ms =
			Clock.Uptime().saturating_sub(Merge_Started).as_millis();

		Stats.Scanned = Merged.Scanned;

		Stats.Skipped = Merged.Skipped;

		Merged.Stats = Stats;

		Merged
	});

	Outcome.Stats.Cache_Errors += Cache_Open_Errors;

	if Cache_Enabled {
		let Writable_Session = Cache_Session.is_some() && !Cache_Read_Only;

		let mut Mutated:BBTreeSet<Shard::FactScanShard> = {
			let Guard = Garbage_Shards
				.lock()
				.unwrap_or_else(|Each| Each.into_inner());

			(*Guard).clone()
		};

		if let Some(Session) = Cache_Session.as_ref() {
			match Session.Flush() {
				Ok(_) => {},

				Err(_) => Outcome.Stats.Cache_Errors += 1,
			}

			match Session.Prune_Each(Cache_Config.Max_Bytes, Clock) {
				Ok(Removed) => {
					Outcome.Stats.Pruned = Removed.values().copied().sum();

					for (Shard, Count) in Removed {
						if Count > 0 {
							Mutated.insert(Shard);
						}
					}
				},

				Err(_) => Outcome.Stats.Cache_Errors += 1,
			}
		}

		// Per-shard compaction: only shards with removals or a total shard-cache
		// size beyond twice Max_Bytes (legacy bloat) are scheduled; a warm scan
		// inside the steady envelope does not call the scheduler, and the shared
		// scheduler skips any no-op the thresholds reject.
		if Writable_Session && (!Mutated.is_empty() || Cache_Config.Max_Bytes > 0) {
			// redb refuses compaction while the session holds a shard database:
			// release the writer handles first, then let the scheduler decide and
			// reclaim per shard.
			drop(Cache_Session);

			if Cache::Store::Compact::Fn(Cache_Config, &Mutated).is_err() {
				Outcome.Stats.Cache_Errors += 1;
			}
		}
	}

	Hosted::FactScan::Metrics::Shared().Record(&Outcome.Stats);

	Ok(Outcome)
}

/// The last-wins policy never invokes the combine; the type satisfies the
/// policy's `Combine` parameter.
struct NeverCombine;

impl Hosted::Remap::Combine::Combine for NeverCombine {

	type Value = String;

	fn Combine(&self, _Left:String, _Right:String) -> String {
		unreachable!("LastWinsSequential never invokes the combine")
	}
}

use std::{
	path::Path,
	sync::atomic::{AtomicU64, AtomicUsize, Ordering},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use rayon::prelude::*;

use Hosted::{
	FactScan::{Parallel, Stats},
	Time::Clock as _,
};

use crate::{
	Fact::Scan::{Cache, Symbols},
	Layout,
};

use super::Source::RunSourceRow as Source;

use Store::Cache::FactScan::Shard;
