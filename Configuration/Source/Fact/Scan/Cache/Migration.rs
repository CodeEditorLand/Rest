//! # Fact::Scan::Cache::Migration: sharded cache adoption, verification and repair
//!
//! ## Contract
//!
//! - `Report`: counts of migrated legacy rows, repaired and removed index
//!   records, whether the manifest was rewritten and the number of valid
//!   indexed paths after verification.
//! - `Migrate(<Config>) -> Result<Report, String>`: reads the valid
//!   current-version index records from the legacy `<Directory>/records.redb`
//!   (before adoption), runs `Store::Cache::FactScan::Shard::Migrate::Fn` (copy
//!   by Relative with rollback of newly created shards on failure, legacy
//!   removed only after every shard flushes), then verifies and repairs the
//!   sharded cache with the legacy expectations: a missing or corrupt index
//!   record with a valid legacy index record is rewritten from the legacy
//!   record bytes in its shard; a corrupt current-version index record without
//!   a valid legacy expectation is removed from its shard; the manifest record
//!   in the Other shard is rewritten (sorted paths) to list exactly the valid
//!   indexed paths across every shard. An absent legacy runs verification and
//!   repair only; a migration failure returns the Store error with the legacy
//!   file untouched (or complete shards plus legacy when only removal failed).
//! - `Verify(<Config>) -> Result<Report, String>`: verifies and repairs an
//!   existing sharded cache without legacy expectations (corruption recovery):
//!   removes corrupt current-version index records and rebuilds the manifest
//!   from valid index records across shards; it never deletes contribution or
//!   symbol records and never creates a shard database when none and no legacy
//!   database exists.
//! - `MUST` treat a corrupt/foreign record as a miss, never panic, and leave
//!   stale-generation records to `Prune`/GC; only current-version index records
//!   and the manifest are repaired.
//!
//! ## Limits
//!
//! - A shard database that cannot be opened fails verification/migration with
//!   an error (the caller counts a cache error); legacy stays for retry during
//!   migration. A corrupt Store envelope under an index key cannot be
//!   identified as an index record by Rest and is left for scan healing/prune.
//! - The legacy manifest is not trusted as a path source: valid legacy index
//!   records and valid shard index records are the authoritative indexed path
//!   set; the manifest is rebuilt from them.

/// Counts of one migration/verification pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// Legacy rows copied into shards by the Store migration leaf.
	pub Migrated: usize,

	/// Valid legacy index records rewritten into their shards.
	pub Index_Repaired: usize,

	/// Corrupt current-version index records removed from their shards.
	pub Index_Removed: usize,

	/// Whether the manifest record was rewritten from the valid index paths.
	pub Manifest_Repaired: bool,

	/// Number of valid indexed paths after the pass.
	pub Paths: usize,
}

/// Valid current-version index records and manifest expectations read from the
/// legacy single-database cache.
#[derive(Default)]
struct Expected {
	/// `Relative -> (index key, raw record bytes without the write
	/// timestamp)`.
	Index: BBTreeMap<String, (String, Vec<u8>)>,
}

/// Migrate a legacy cache (when present), then verify and repair shards.
pub fn Migrate(
	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Result<Report, String> {
	if !Config.Enabled || Config.Directory.as_os_str().is_empty() {
		return Ok(Report::default());
	}

	let Expected = Read_Legacy(Config)?;

	let Migrated = if ::Store::Cache::FactScan::Path::Fn(Config).is_file() {
		::Store::Cache::FactScan::Shard::Migrate::Fn(Config)?
	} else {
		0
	};

	Repair(Config, &Expected, Migrated)
}

/// Verify and repair an existing sharded cache without legacy expectations.
pub fn Verify(
	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Result<Report, String> {
	if !Config.Enabled || Config.Directory.as_os_str().is_empty() {
		return Ok(Report::default());
	}

	Repair(Config, &Expected::default(), 0)
}

/// Read valid current-version index records from the legacy single database.
fn Read_Legacy(
	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Result<Expected, String> {
	let mut Expected = Expected::default();

	if !::Store::Cache::FactScan::Path::Fn(Config).is_file() {
		return Ok(Expected);
	}

	let Keys = ::Store::Cache::FactScan::Keys::Fn(Config)?;

	for Key in Keys {
		let Some(Bytes) = ::Store::Cache::FactScan::Read_Raw::Fn(Config, &Key)
		else {
			continue;
		};

		let Some(Envelope) =
			::Store::Cache::FactScan::Record::Decode(&Bytes, &Key)
		else {
			continue;
		};

		if Envelope.Version != Config.Version || Envelope.Relative.is_empty() {
			continue;
		}

		let Index_Key =
			super::Key::Index::Fn(&Config.Version, &Envelope.Relative);

		if Key != Index_Key {
			continue;
		}

		if Valid_Index(&Envelope, &Key, &Config.Version) {
			Expected.Index.insert(Envelope.Relative.clone(), (Key, Bytes));
		}
	}

	Ok(Expected)
}

/// Whether a Store envelope decodes as a valid Rest index record for its key.
fn Valid_Index(
	Envelope: &::Store::Cache::FactScan::Record::Envelope,

	Key: &str,

	Version: &str,
) -> bool {
	let Some(Data) = super::Record::Codec::Decode(&Envelope.Payload) else {
		return false;
	};

	let Record = Rest_Record(Envelope, Data);

	super::Record::Into_Index(Record, Key, Version, &Envelope.Relative)
		.is_some()
}

/// Build the Hosted record envelope view over a Store envelope and Rest
/// payload.
fn Rest_Record(
	Envelope: &::Store::Cache::FactScan::Record::Envelope,

	Data: super::Record::Data,
) -> super::Record::CacheRecordRow {
	Hosted::FactScan::Record::FactScanRecordRow {
		Schema: Envelope.Schema.clone(),

		Key: Envelope.Key.clone(),

		Version: Envelope.Version.clone(),

		Relative: Envelope.Relative.clone(),

		Content_SHA256: Envelope.Content_SHA256.clone(),

		Kinds_SHA256: Envelope.Kinds_SHA256.clone(),

		Enums_SHA256: Envelope.Enums_SHA256.clone(),

		Data,
	}
}

/// Verify and repair per-shard index records and the manifest.
fn Repair(
	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Expected: &Expected,

	Migrated: usize,
) -> Result<Report, String> {
	let mut Report = Report { Migrated, ..Report::default() };

	if !::Store::Cache::FactScan::Shard::Present::Fn(Config)
		&& !::Store::Cache::FactScan::Path::Fn(Config).is_file()
	{
		return Ok(Report);
	}

	let Session =
		::Store::Cache::FactScan::Shard::Session::Open_Advisory(Config)?;

	if !Session.Is_Writable() {
		return Ok(Report);
	}

	let Manifest_Key = super::Key::Index_Manifest::Fn(&Config.Version);

	let mut Valid: BBTreeSet<String> = BBTreeSet::new();

	let mut Corrupt: BBTreeSet<String> = BBTreeSet::new();

	for Shard in ::Store::Cache::FactScan::Shard::All::Fn() {
		let Shard_Config =
			::Store::Cache::FactScan::Shard::Configuration::Fn(Config, Shard);

		if !::Store::Cache::FactScan::Path::Fn(&Shard_Config).is_file() {
			continue;
		}

		let Shard_Session =
			::Store::Cache::FactScan::Session::Open_Advisory(&Shard_Config)?;

		for Key in Shard_Session.Keys()? {
			let Some(Envelope) = Shard_Session.Read(&Key) else {
				continue;
			};

			if Envelope.Version != Config.Version
				|| Envelope.Relative.is_empty()
			{
				continue;
			}

			let Index_Key =
				super::Key::Index::Fn(&Config.Version, &Envelope.Relative);

			if Key != Index_Key {
				continue;
			}

			if Valid_Index(&Envelope, &Key, &Config.Version) {
				Valid.insert(Envelope.Relative.clone());
			} else {
				Corrupt.insert(Envelope.Relative.clone());
			}
		}
	}

	// Repair missing/corrupt index records from valid legacy index records.
	for (Relative, (Key, Bytes)) in &Expected.Index {
		if Valid.contains(Relative) {
			continue;
		}

		let _ = Session.Write_Raw(Relative, Key, Bytes)?;

		Valid.insert(Relative.clone());

		Corrupt.remove(Relative);

		Report.Index_Repaired += 1;

		let Shard = ::Store::Cache::FactScan::Shard::Of::Relative(Relative);

		::Store::Cache::FactScan::Shard::Metrics::Migration_Repair(
			Shard, 1, 0, 0,
		);
	}

	// Remove corrupt current-version index records with no legacy expectation.
	for Relative in Corrupt.iter() {
		if Expected.Index.contains_key(Relative) {
			continue;
		}

		let Key = super::Key::Index::Fn(&Config.Version, Relative);

		if Session.Remove(Relative, &Key)? {
			Report.Index_Removed += 1;

			let Shard = ::Store::Cache::FactScan::Shard::Of::Relative(Relative);

			::Store::Cache::FactScan::Shard::Metrics::Migration_Repair(
				Shard, 0, 1, 0,
			);
		}

		Valid.remove(Relative);
	}

	let Paths: Vec<String> = Valid.iter().cloned().collect();

	let Existing = super::Store::Read::Fn(&Session, "", &Manifest_Key)
		.and_then(|Record| {
			super::Record::Into_Index_Manifest(
				Record,
				&Manifest_Key,
				&Config.Version,
			)
		});

	let Matches = Existing.as_ref().is_some_and(|Each| *Each == Paths);

	if !Matches {
		let Record = super::Record::Index_Manifest(
			&Manifest_Key,
			&Config.Version,
			Paths.clone(),
		);

		if super::Store::Write::Fn(&Session, &Record)? {
			Report.Manifest_Repaired = true;

			::Store::Cache::FactScan::Shard::Metrics::Migration_Repair(
				::Store::Cache::FactScan::Shard::FactScanShard::Other,
				0,
				0,
				1,
			);
		}
	}

	Report.Paths = Paths.len();

	let _ = Session.Flush()?;

	Ok(Report)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
