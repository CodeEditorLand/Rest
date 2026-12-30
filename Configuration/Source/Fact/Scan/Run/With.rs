//! # Fact::Scan::Run::With: derive all facts with the given kinds
//!
//! ## Contract
//!
//! - `Fn(<Paths>, <Kinds>) -> anyhow::Result<Outcome::Struct>`: derives every
//!   fact from one walk with the given declared kinds plus any promoted from
//!   the store, using the cache settings resolved from the environment (the
//!   per-file cache is on by default; a false `LAND_FACT_CACHE` disables it,
//!   and a cold cache still performs the full scan and collect).
//! - `Configured(<Paths>, <Kinds>, <CacheConfig>)`: the same walk with an
//!   explicit cache configuration (tests and embedders); the outcome's `Stats`
//!   carries the typed counters and phase timings. When the cache is enabled it
//!   opens one typed redb cache session (`Store::Cache::FactScan`) for the
//!   whole scan and shares its writer handle across the parallel workers;
//!   writes buffer in bounded batches and the scan flushes and prunes on the
//!   same held session. When another writer holds the cache database the
//!   session is a read-only advisory fallback: warm records are still reused,
//!   writes and prune are skipped, and the writer fallback is counted once in
//!   `Cache_Errors` with `Cache_Read_Only` set.
//! - `Configured_With_Clock(<Paths>, <Kinds>, <CacheConfig>, <Clock>)`: the
//!   same walk whose phase timings and cache prune read the injected
//!   `Hosted::Time::Clock` monotonic uptime.
//! - `MUST` read each candidate file once, hash that text once, and share both
//!   the text and the digest between the symbol pre-pass, the per-file
//!   collector and the cache key.
//! - `MUST` merge per-file results in walk order, so the record lists keep the
//!   order a sequential pass produced regardless of worker count or cache hits.
//! - `MUST` merge the per-file enum/const table in walk order, with later files
//!   winning and const pairs overriding enum pairs, through
//!   `Hosted::Remap::GroupByKey::Fn` with `CollisionPolicy::LastWinsSequential`
//!   (mechanism: `NeverCombine`).
//! - `MUST` treat the cache as advisory: a missing, corrupt or stale record is
//!   a miss that runs the collector; a failed cache open, read or write is
//!   counted and never fails the scan.
//! - `MUST` reclaim freed cache pages after the post-scan prune: when records
//!   were removed (stale-generation eviction or the byte budget) or the
//!   database file exceeds `Legacy_Bloat_Multiple` times `Max_Bytes`, drop the
//!   writable session and compact through `Cache::Store::Compact`; a warm scan
//!   inside redb's steady-state envelope (a compacted cache settles near 1.5x
//!   the record-byte budget because leaf pairs larger than one page are
//!   rounded to power-of-two buddy blocks) does not pay for a no-op compact. A
//!   compaction failure is counted in `Cache_Errors` and never fails the scan.
//!   A read-only advisory session never compacts.
//! - `MUST NOT` write anything except optional cache records in the configured
//!   Store-owned cache database; the fact tree is written by the caller from
//!   the returned outcome.
//!
//! ## Limits
//!
//! - A contribution record is keyed by the content SHA-256, the relative path,
//!   the collector version, the kinds digest and the merged enum/const digest;
//!   a change to any of them misses the affected records. Editing a file whose
//!   enum/const pairs change therefore re-collects every file (the table digest
//!   changed), while editing any other file re-collects only that file.
//! - The symbol pre-pass is cached per file by content SHA-256, relative path
//!   and collector version; a file that mentions both `enum ` and a quoted
//!   `const ` is parsed once here instead of twice.
//! - Concurrency is bounded by the rayon pool: the process-wide pool by
//!   default, or a per-scan pool of `LAND_FACT_SCAN_THREADS` (clamped `1..=64`)
//!   workers.

/// Derive all facts from one walk with the given fact kinds: the declared
/// kinds plus any promoted from the store, using the environment's cache
/// settings.
pub fn Fn(
	Paths:&Layout::Struct,

	Kinds:&[Store::Knowledge::FactKind::Type],
) -> anyhow::Result<super::super::Outcome::Struct> {
	Configured(Paths, Kinds, &Cache::Config::From_Env::Fn())
}

/// Derive all facts from one walk with an explicit cache configuration.
pub fn Configured(
	Paths:&Layout::Struct,

	Kinds:&[Store::Knowledge::FactKind::Type],

	Cache_Config:&Hosted::FactScan::Configuration::Struct,
) -> anyhow::Result<super::super::Outcome::Struct> {
	let Clock = Hosted::Time::System_Clock::New();

	Configured_With_Clock(Paths, Kinds, Cache_Config, &Clock)
}

/// Derive all facts from one walk with an explicit cache configuration and an
/// injected monotonic clock for phase timings.
pub fn Configured_With_Clock(
	Paths:&Layout::Struct,

	Kinds:&[Store::Knowledge::FactKind::Type],

	Cache_Config:&Hosted::FactScan::Configuration::Struct,

	Clock:&dyn Hosted::Time::Clock,
) -> anyhow::Result<super::super::Outcome::Struct> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	// Collect the candidate files first, in walk order; each file is then
	// read once and the read, digest, parse and collectors of each file run
	// on rayon's work-stealing pool. The per-file results are merged below in
	// walk order, so the record lists keep the order a sequential pass
	// produced.
	let Candidate_Paths = super::super::File::Fn::Fn(&Root);

	let Kinds_Digest =
		if Cache_Config.Enabled { Cache::Key::Kinds::Fn(Kinds) } else { None };

	let Cache_Enabled = Cache_Config.Enabled
		&& !Cache_Config.Directory.as_os_str().is_empty()
		&& Kinds_Digest.is_some();

	// One held writer handle for the whole scan: parallel workers share it,
	// writes buffer in bounded batches and commit together, and redb allows
	// concurrent readers. A writer refusal falls back to a read-only advisory
	// session (counted once, warm records still reused); a failed open with no
	// usable database is counted and the scan continues uncached.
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

	let mut Outcome = Parallel::Run(Threads, || {
		let mut Stats = Stats::Struct::default();

		Stats.Files = Candidate_Paths.len();

		Stats.Cache_Enabled = Cache_Enabled;

		Stats.Cache_Read_Only = Cache_Read_Only;

		Stats.Threads = Parallel::Threads(Threads);

		let Kinds_Digest = Kinds_Digest.as_deref().unwrap_or("");

		// Phase 1: read every candidate once and hash that text once. A read
		// failure stays as `None` and is counted as `Skipped` by the collector.
		let Read_Started = Clock.Uptime();

		let Sources:Vec<Source> = Candidate_Paths
			.into_par_iter()
			.map(|(Path, Relative):(std::path::PathBuf, String)| {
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
						}
					},

					Err(_) => {
						Source { Path, Relative, Text:None, SHA:None, Bytes:0 }
					},
				}
			})
			.collect();

		Stats.Read_Ms = Clock.Uptime().saturating_sub(Read_Started).as_millis();

		Stats.Bytes_Read = Sources.iter().map(|Each| Each.Bytes).sum();

		// Phase 2: the cross-file key table (`Enum.Member -> value` plus the
		// all-caps string constants `NAME -> value`) is a pre-pass over the
		// already-read text. Each file's pairs are extracted (or reused from
		// the cache) in parallel, then merged here in walk order through
		// `Hosted::Remap::GroupByKey::Fn` with `LastWinsSequential`: all enum
		// pairs first, then all const pairs, each later file winning on the
		// same key, exactly as the sequential pre-pass merged them.
		let Symbols_Started = Clock.Uptime();

		let Extracted:Vec<Symbols::Struct> = Sources
			.par_iter()
			.map(|Each| {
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
		// stores the partial for the next run.
		let Collect_Started = Clock.Uptime();

		let Cached = AtomicUsize::new(0);

		let Parsed = AtomicUsize::new(0);

		let Bytes_Cached = AtomicU64::new(0);

		let Cache_Writes = AtomicUsize::new(0);

		let Cache_Errors = AtomicUsize::new(0);

		let Parts:Vec<super::super::Partial::Struct> = Sources
			.par_iter()
			.map(|Each| {
				let Key = if Cache_Enabled {
					Each.SHA.as_deref().map(|SHA| {
						Cache::Key::Contribution::Fn(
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

				if let (Some(Session), Some(Key), Some(SHA)) =
					(Session, Key.as_deref(), Each.SHA.as_deref())
				{
					if let Some(Payload) = Cache::Store::Read::Fn(Session, Key)
						.and_then(|Record| {
							Cache::Record::Into_Contribution(
								Record,
								Key,
								&Cache_Config.Version,
								&Each.Relative,
								SHA,
								Kinds_Digest,
								&Enums_Digest,
							)
						}) {
						Cached.fetch_add(1, Ordering::Relaxed);

						Bytes_Cached.fetch_add(Each.Bytes, Ordering::Relaxed);

						return Payload;
					}
				}

				let Part = super::super::Collect::Fn(
					&Each.Path,
					&Each.Relative,
					Each.Text.as_deref(),
					Kinds,
					&Enum_Table,
				);

				Parsed.fetch_add(1, Ordering::Relaxed);

				if let (Some(Session), Some(Key), Some(SHA)) =
					(Session, Key.as_deref(), Each.SHA.as_deref())
				{
					let Record = Cache::Record::Contribution(
						Key,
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
			})
			.collect();

		Stats.Collect_Ms =
			Clock.Uptime().saturating_sub(Collect_Started).as_millis();

		Stats.Cached = Cached.load(Ordering::Relaxed);

		Stats.Parsed = Parsed.load(Ordering::Relaxed);

		Stats.Bytes_Cached = Bytes_Cached.load(Ordering::Relaxed);

		Stats.Cache_Writes += Cache_Writes.load(Ordering::Relaxed);

		Stats.Cache_Errors += Cache_Errors.load(Ordering::Relaxed);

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

	// Release the shared session view before the post-scan prune and the
	// compaction hand-off, which needs to drop the held writer handle.
	drop(Session);

	if Cache_Enabled {
		let Writable_Session = Cache_Session.is_some() && !Cache_Read_Only;

		let mut Compact_Needed = false;

		if let Some(Session) = Cache_Session.as_ref() {
			match Session.Flush() {
				Ok(_) => {},

				Err(_) => Outcome.Stats.Cache_Errors += 1,
			}

			match Session.Prune(Cache_Config.Max_Bytes, Clock) {
				Ok(Removed) => {
					Outcome.Stats.Pruned = Removed;

					Compact_Needed = Removed > 0;
				},

				Err(_) => Outcome.Stats.Cache_Errors += 1,
			}
		}

		// A database left with freed pages beyond the steady-state envelope is
		// legacy bloat: compact it even when this scan removed nothing. A healthy
		// compacted cache settles near 1.5x the record-byte budget, so the
		// fallback threshold is twice the budget; a warm scan inside the envelope
		// must not pay for a no-op compact.
		if Writable_Session && Cache_Config.Max_Bytes > 0 {
			let Bloat_Limit = Cache_Config
				.Max_Bytes
				.saturating_mul(Legacy_Bloat_Multiple);

			if std::fs::metadata(::Store::Cache::FactScan::Path::Fn(
				Cache_Config,
			))
			.map(|Each| Each.len() > Bloat_Limit)
			.unwrap_or(false)
			{
				Compact_Needed = true;
			}
		}

		if Compact_Needed && Writable_Session {
			// redb refuses compaction while the session holds the database:
			// release the writer first, then reclaim the freed pages.
			drop(Cache_Session);

			if Cache::Store::Compact::Fn(Cache_Config).is_err() {
				Outcome.Stats.Cache_Errors += 1;
			}
		}
	}

	Ok(Outcome)
}

/// Multiple of the record-byte budget above which the cache database is
/// treated as legacy bloat and compacted after a scan even when the prune
/// removed nothing. redb rounds leaf pairs larger than one page to
/// power-of-two buddy blocks, so a healthy steady-state cache settles near
/// 1.5x the record-byte budget; a warm scan inside that envelope must not pay
/// for a no-op compact.
const Legacy_Bloat_Multiple:u64 = 2;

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

use rayon::prelude::*;
use Hosted::{
	FactScan::{Parallel, Stats},
	Time::Clock as _,
};

use crate::{
	Fact::Scan::{Cache, Symbols},
	Layout,
};
use super::Source::Struct as Source;
