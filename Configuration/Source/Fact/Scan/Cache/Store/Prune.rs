//! # Fact::Scan::Cache::Store::Prune: keep the cache directory bounded
//!
//! ## Contract
//!
//! - `Fn(<Config>) -> Result<usize, String>`: walks `<Dir>/records`; removes
//!   `*.tmp` files older than one hour (abandoned interrupted writes); when
//!   `Max_Bytes > 0` and the `*.json` records exceed the budget, removes the
//!   oldest records (by modification time, path as tie-break) until the total
//!   fits; returns the number of files removed.
//! - `MUST` touch only `*.tmp` and `*.json` files below `<Dir>/records`; a
//!   missing records directory is `Ok(0)`.
//! - `MUST` treat a failed removal as a skipped file, not an error.
//!
//! ## Limits
//!
//! - Modification time is the only age signal; a fresh checkout or copy that
//!   rewrites times may evict a still-useful record, which only costs one
//!   recomputation.
//! - `Max_Bytes == 0` disables the budget and only cleans abandoned
//!   temporaries.
//! - No lock: a concurrent reader may miss a record this prune removes.

use std::{
	path::{Path, PathBuf},
	time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Age after which a `*.tmp` file is abandoned.
const Temp_Stale:Duration = Duration::from_secs(3600);

/// Prune the cache directory to its byte budget.
pub fn Fn(Config:&super::super::Config::Struct) -> Result<usize, String> {
	let Records = Config.Dir.join("records");

	if !Records.is_dir() {
		return Ok(0);
	}

	let Now = SystemTime::now();

	let mut Files:Vec<PathBuf> = Vec::new();

	Collect(&Records, &mut Files);

	let mut Records_Kept:Vec<(PathBuf, u64, SystemTime)> = Vec::new();

	let mut Removed = 0usize;

	for Path in Files {
		let Ok(Meta) = std::fs::metadata(&Path) else {
			continue;
		};

		if !Meta.is_file() {
			continue;
		}

		let Name = Path
			.file_name()
			.map(|Each| Each.to_string_lossy().into_owned())
			.unwrap_or_default();

		let Modified = Meta.modified().unwrap_or(UNIX_EPOCH);

		if Name.ends_with(".tmp") {
			let Abandoned =
				Now.duration_since(Modified).is_ok_and(|Age| Age > Temp_Stale);

			if Abandoned && std::fs::remove_file(&Path).is_ok() {
				Removed += 1;
			}

			continue;
		}

		if Name.ends_with(".json") {
			Records_Kept.push((Path, Meta.len(), Modified));
		}
	}

	if Config.Max_Bytes == 0 {
		return Ok(Removed);
	}

	let mut Total:u64 = Records_Kept.iter().map(|(_, Len, _)| *Len).sum();

	if Total <= Config.Max_Bytes {
		return Ok(Removed);
	}

	Records_Kept.sort_by(|Left, Right| {
		Left.2.cmp(&Right.2).then_with(|| Left.0.cmp(&Right.0))
	});

	for (Path, Len, _) in Records_Kept {
		if Total <= Config.Max_Bytes {
			break;
		}

		if std::fs::remove_file(&Path).is_ok() {
			Total = Total.saturating_sub(Len);

			Removed += 1;
		}
	}

	Ok(Removed)
}

/// Collect every entry below `Dir` into `Out`; unreadable directories are
/// skipped.
fn Collect(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Collect(&Path, Out);
		} else {
			Out.push(Path);
		}
	}
}
