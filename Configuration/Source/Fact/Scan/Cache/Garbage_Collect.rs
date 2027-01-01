//! # Fact::Scan::Cache::Garbage_Collect: live-key tracking and unreferenced record GC
//!
//! ## Contract
//!
//! - `Reference`: the live-key set of one scan database for a semantic cache
//!   version: the indexed-path manifest key, every indexed file's path-keyed
//!   index key, its content-addressed contribution key (for the current kinds
//!   and enum-table digests) and, when the index entry says the file needs the
//!   symbol pre-pass, its content-addressed symbol key.
//! - `Reference::New(<Version>)` starts with the manifest key.
//! - `Reference::Add_File(...)` adds one indexed file's index, contribution and
//!   (when needed) symbol keys.
//! - `Reference::Grouped(<Version>, <Files>, <Kinds>, <Enums>) -> BBTreeMap<G,
//!   Reference>`: partitions the live-key sets by a caller-supplied
//!   source-group classifier (`G: Ord`), each group starting with its own
//!   manifest key; the shard owner supplies the classifier
//!   (`Store::Cache::FactScan::Shard::Of:: Relative` when the sharded cache is
//!   wired), so GC reference tracking stays with the producer while group
//!   membership stays with the shard owner.
//! - `Reference::From_Cache(<Session>, <Config>, <Kinds>, <Enums>) ->
//!   Option<Reference>`: reads the manifest and every manifest path's index
//!   record from the held session; returns `None` when the kinds or enum-table
//!   digest is empty, or when the manifest or any index record is missing,
//!   corrupt or foreign, so GC skips that database instead of guessing
//!   liveness.
//! - `Collect(<Session>, <Keep>, <Limit>) -> Result<usize, String>`: runs
//!   `Session::Collect_Garbage` on the held scan session; the caller's existing
//!   Flush/Prune/Compact flow owns the write lifecycle. The same call works on
//!   the sharded Store session (task-452): its `Collect_Garbage(Keep, Limit)`
//!   runs the global live-key superset on every present shard; `Reference::
//!   Grouped` supplies per-shard live-key sets for `Shard::Garbage_Collect::Fn`
//!   or `Shard::Session::Collect_Garbage_By_Shard` when per-shard reference
//!   isolation is preferred.
//! - `Fn(<Config>, <Kinds>, <Enums>, <Limit>) -> Result<usize, String>`:
//!   standalone GC: opens the cache session, builds the reference from the
//!   manifest/index records, drops the session and runs the Store GC leaf
//!   (which schedules compaction after removals); disabled, empty, read-only,
//!   missing or corrupt manifest/index is `Ok(0)` and changes nothing.
//! - `MUST` never treat a live key as garbage: an incomplete reference skips
//!   GC; deletion is idempotent and resumable and leaves stale-generation,
//!   corrupt, foreign and raw records to `Prune` and the byte budget.
//!
//! ## Limits
//!
//! - Contribution keys depend on the declared fact kinds and the merged
//!   enum/const table digest; callers pass the current digests (an empty digest
//!   skips GC so a live contribution is never mistaken for garbage).
//! - The manifest is the reference root for standalone GC: a missing or corrupt
//!   manifest or index record skips GC for that database. The scan path builds
//!   its reference from the scan's own indexed files and skips GC when a
//!   candidate read failed.
//! - Per-source-group ready: each database/configuration has its own
//!   manifest/index reference set and GC call; a corrupt shard never blocks
//!   another shard's GC. On the sharded session the pathless manifest lives in
//!   the Other shard and each index record lives in its `Relative` shard; a
//!   corrupt or absent shard makes `From_Cache` return `None` (GC skipped)
//!   while per-shard `Grouped` GC with `Shard::Garbage_Collect::Fn` skips only
//!   the failing shard and continues the others.

/// The live-key set of one scan database for a semantic cache version.
pub struct Reference {
	/// Every key the current scan can read: manifest, index, contribution and
	/// needed symbol keys.
	pub Keys: BBTreeSet<String>,
}

impl Reference {
	/// Start a reference with the indexed-path manifest key.
	pub fn New(Version: &str) -> Self {
		let mut Keys = BBTreeSet::new();

		Keys.insert(super::Key::Index_Manifest::Fn(Version));

		Reference { Keys }
	}

	/// Add one indexed file's index, contribution and (when needed) symbol
	/// keys.
	pub fn Add_File(
		&mut self,

		Version: &str,

		Relative: &str,

		Content_SHA256: &str,

		Needs_Symbols: bool,

		Kinds_SHA256: &str,

		Enums_SHA256: &str,
	) {
		self.Keys.insert(super::Key::Index::Fn(Version, Relative));

		self.Keys.insert(super::Key::Contribution::Fn(
			Version,
			Relative,
			Content_SHA256,
			Kinds_SHA256,
			Enums_SHA256,
		));

		if Needs_Symbols {
			self.Keys.insert(super::Key::Symbols::Fn(
				Version,
				Relative,
				Content_SHA256,
			));
		}
	}

	/// The complete live-key set.
	pub fn Keys(&self) -> &BBTreeSet<String> { &self.Keys }

	/// Partition the live-key sets by source group: each group gets its own
	/// manifest key plus the index, contribution and needed symbol keys of the
	/// files whose `Relative` maps to that group. `Files` yields
	/// `(Group, Relative, Content_SHA256, Needs_Symbols)`.
	pub fn Grouped<G, I>(
		Version: &str,

		Files: I,

		Kinds_SHA256: &str,

		Enums_SHA256: &str,
	) -> BBTreeMap<G, Reference>
	where
		G: Ord + Clone,
		I: IntoIterator<Item = (G, String, String, bool)>, {
		let mut Groups: BBTreeMap<G, Reference> = BBTreeMap::new();

		for (Group, Relative, Content_SHA256, Needs_Symbols) in Files {
			if !Groups.contains_key(&Group) {
				Groups.insert(Group.clone(), Reference::New(Version));
			}

			if let Some(Entry) = Groups.get_mut(&Group) {
				Entry.Add_File(
					Version,
					&Relative,
					&Content_SHA256,
					Needs_Symbols,
					Kinds_SHA256,
					Enums_SHA256,
				);
			}
		}

		Groups
	}

	/// Build the reference from a held session's manifest and per-file index
	/// records; `None` when either is incomplete or corrupt, or a digest is
	/// empty.
	pub fn From_Cache(
		Session: &super::Store::Session,

		Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

		Kinds_SHA256: &str,

		Enums_SHA256: &str,
	) -> Option<Self> {
		if Kinds_SHA256.is_empty() || Enums_SHA256.is_empty() {
			return None;
		}

		let Manifest_Key = super::Key::Index_Manifest::Fn(&Config.Version);

		let Paths = super::Store::Read::Fn(Session, "", &Manifest_Key)
			.and_then(|Record| {
				super::Record::Into_Index_Manifest(
					Record,
					&Manifest_Key,
					&Config.Version,
				)
			})?;

		let mut Reference = Reference::New(&Config.Version);

		for Relative in Paths {
			let Key = super::Key::Index::Fn(&Config.Version, &Relative);

			let (Entry, Content_SHA256) = super::Store::Read::Fn(
				Session, &Relative, &Key,
			)
			.and_then(|Record| {
				super::Record::Into_Index(
					Record,
					&Key,
					&Config.Version,
					&Relative,
				)
			})?;

			Reference.Add_File(
				&Config.Version,
				&Relative,
				&Content_SHA256,
				Entry.Needs_Symbols,
				Kinds_SHA256,
				Enums_SHA256,
			);
		}

		Some(Reference)
	}
}

/// Remove unreferenced records through the held scan session.
pub fn Collect(
	Session: &super::Store::Session,

	Keep: &BBTreeSet<String>,

	Limit: usize,
) -> Result<usize, String> {
	Session.Collect_Garbage(Keep, Limit)
}

/// Remove unreferenced records with each shard's own live-key set and return
/// the removed count per shard.
pub fn Collect_Grouped(
	Session: &super::Store::Session,

	Keep: &BBTreeMap<
		::Store::Cache::FactScan::Shard::FactScanShard,
		BBTreeSet<String>,
	>,

	Limit: usize,
) -> Result<
	BBTreeMap<::Store::Cache::FactScan::Shard::FactScanShard, usize>,
	String,
> {
	Session.Collect_Garbage_By_Shard_Each(Keep, Limit)
}

/// Build per-shard live-key sets from the sharded session's manifest and index
/// records; `None` when either is incomplete or corrupt or a digest is empty.
fn Reference_By_Shard(
	Session: &super::Store::Session,

	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Kinds_SHA256: &str,

	Enums_SHA256: &str,
) -> Option<
	BBTreeMap<
		::Store::Cache::FactScan::Shard::FactScanShard,
		BBTreeSet<String>,
	>,
> {
	if Kinds_SHA256.is_empty() || Enums_SHA256.is_empty() {
		return None;
	}

	let Manifest_Key = super::Key::Index_Manifest::Fn(&Config.Version);

	let Paths = super::Store::Read::Fn(Session, "", &Manifest_Key).and_then(
		|Record| {
			super::Record::Into_Index_Manifest(
				Record,
				&Manifest_Key,
				&Config.Version,
			)
		},
	)?;

	let mut Files: Vec<(
		::Store::Cache::FactScan::Shard::FactScanShard,
		String,
		String,
		bool,
	)> = Vec::new();

	for Relative in Paths {
		let Key = super::Key::Index::Fn(&Config.Version, &Relative);

		let (Entry, Content_SHA256) = super::Store::Read::Fn(
			Session, &Relative, &Key,
		)
		.and_then(|Record| {
			super::Record::Into_Index(Record, &Key, &Config.Version, &Relative)
		})?;

		Files.push((
			::Store::Cache::FactScan::Shard::Of::Relative(&Relative),
			Relative,
			Content_SHA256,
			Entry.Needs_Symbols,
		));
	}

	let Groups =
		Reference::Grouped(&Config.Version, Files, Kinds_SHA256, Enums_SHA256);

	let mut Keep: BBTreeMap<
		::Store::Cache::FactScan::Shard::FactScanShard,
		BBTreeSet<String>,
	> = BBTreeMap::new();

	for (Shard, Each) in Groups {
		Keep.insert(Shard, Each.Keys().clone());
	}

	Keep.entry(::Store::Cache::FactScan::Shard::FactScanShard::Other)
		.or_insert_with(|| {
			let mut Keys = BBTreeSet::new();

			Keys.insert(Manifest_Key.clone());

			Keys
		});

	Some(Keep)
}

/// Standalone GC: build the reference from the cache manifest/index records,
/// then remove unreferenced records and schedule compaction after removals.
pub fn Fn(
	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Kinds_SHA256: &str,

	Enums_SHA256: &str,

	Limit: usize,
) -> Result<usize, String> {
	if !Config.Enabled
		|| Config.Directory.as_os_str().is_empty()
		|| Kinds_SHA256.is_empty()
		|| Enums_SHA256.is_empty()
		|| (!::Store::Cache::FactScan::Shard::Present::Fn(Config)
			&& !::Store::Cache::FactScan::Path::Fn(Config).is_file())
	{
		return Ok(0);
	}

	let Session = match super::Store::Open::Fn(Config) {
		Ok(Some(Session)) => Session,

		Ok(None) => return Ok(0),

		Err(Why) => return Err(Why),
	};

	if !Session.Is_Writable() {
		return Ok(0);
	}

	let Keep = match Reference_By_Shard(
		&Session,
		Config,
		Kinds_SHA256,
		Enums_SHA256,
	) {
		Some(Keep) => Keep,

		None => return Ok(0),
	};

	drop(Session);

	::Store::Cache::FactScan::Shard::Garbage_Collect::Fn(Config, &Keep, Limit)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
