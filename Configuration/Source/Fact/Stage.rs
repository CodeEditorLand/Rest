//! # Fact::Stage: the all-or-nothing staged write of one fact generation
//!
//! ## Contract
//!
//! - `Begin(<Final>) -> Result<Stage, String>`: takes the fact generation lock
//!   (`<Final>/.fact.lock`) and creates a unique staging directory beside the
//!   final tree (`<Final>/.staging-<pid>-<nanos>`). A second generation waits
//!   for the lock (bounded wait); a lock older than one hour is treated as
//!   stale.
//! - `Dir()`: the staging directory every writer receives instead of the final
//!   directory.
//! - `Commit(<Scanned>, <Skipped>)`: builds the manifest from the staged files
//!   (`Fact::Manifest::Commit_From`), writes every staged table whose bytes
//!   differ into the final directory through `Hosted::File::WriteChangedAtomic`
//!   (temporary sibling + rename; an identical table is left untouched so its
//!   mtime and the downstream content-addressed derivation caches survive a
//!   warm regeneration), and writes `manifest.json` LAST as the commit marker.
//!   On any error the manifest is not committed and the previous manifest keeps
//!   pointing at the previous table bytes; the next freshness check reports the
//!   mismatch and regenerates.
//! - `Drop`: removes the staging directory and releases the lock when the stage
//!   was not committed; a failed generation therefore leaves the final fact
//!   tree untouched.
//! - `MUST` never write into the final tree before every staged pass succeeded:
//!   `Fact::Fn` only calls `Commit` when no required pass failed.
//!
//! ## Limits
//!
//! - Each table replacement is atomic (rename); the set of tables is
//!   all-or-nothing by the manifest-last protocol, not one filesystem
//!   transaction. A crash between table renames leaves the old manifest, which
//!   the freshness gate reports as `table-digest` and regenerates.
//! - The lock is advisory between processes that both use `Fact::Stage`; it is
//!   not a filesystem lock shared with arbitrary readers.
//! - It does not fsync; see `Hosted::File::WriteAtomic`.

use std::{
	fs::OpenOptions,
	io::Write as _,
	path::{Path, PathBuf},
	time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Lock wait before refusing: a full scan can take several minutes.
const Lock_Wait:Duration = Duration::from_secs(1800);

/// Age after which a lock file is considered abandoned.
const Lock_Stale:Duration = Duration::from_secs(3600);

/// One in-progress staged fact generation.
pub struct Stage {
	Final:PathBuf,

	Staging:PathBuf,

	Lock:PathBuf,

	Done:bool,
}

/// Take the fact generation lock and create the staging directory.
///
/// # Errors
///
/// Returns a message when the lock cannot be taken before the wait deadline or
/// the staging directory cannot be created.
pub fn Begin(Final:&Path) -> Result<Stage, String> {
	std::fs::create_dir_all(Final)
		.map_err(|Why| format!("fact dir {}: {Why}", Final.display()))?;

	let Lock = Final.join(".fact.lock");

	let Deadline = Instant::now() + Lock_Wait;

	loop {
		match OpenOptions::new().write(true).create_new(true).open(&Lock) {
			Ok(mut File) => {
				let _ = writeln!(
					File,
					"pid={} at={}",
					std::process::id(),
					SystemTime::now()
						.duration_since(UNIX_EPOCH)
						.map(|Each| Each.as_secs())
						.unwrap_or(0)
				);

				break;
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::AlreadyExists => {
				let Stale = std::fs::metadata(&Lock)
					.ok()
					.and_then(|Each| Each.modified().ok())
					.and_then(|Each| Each.elapsed().ok())
					.is_some_and(|Elapsed| Elapsed > Lock_Stale);

				if Stale {
					let _ = std::fs::remove_file(&Lock);

					continue;
				}

				if Instant::now() >= Deadline {
					return Err(format!(
						"fact generation lock {} is held by another run; wait \
						 for it to finish or remove the lock when no Rest Fact \
						 is running",
						Lock.display()
					));
				}

				std::thread::sleep(Duration::from_millis(250));
			},

			Err(Why) => {
				return Err(format!(
					"fact generation lock {}: {Why}",
					Lock.display()
				));
			},
		}
	}

	let Nanos = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	let Staging =
		Final.join(format!(".staging-{}-{Nanos}", std::process::id()));

	if let Err(Why) = std::fs::create_dir_all(&Staging) {
		let _ = std::fs::remove_file(&Lock);

		return Err(format!("fact staging {}: {Why}", Staging.display()));
	}

	Ok(Stage { Final:Final.to_path_buf(), Staging, Lock, Done:false })
}

impl Stage {
	/// The staging directory every fact writer receives.
	pub fn Dir(&self) -> &Path { &self.Staging }

	/// Commit every staged table and the manifest into the final directory.
	///
	/// # Errors
	///
	/// Returns a message when the manifest cannot be built, a table cannot be
	/// read or written, or the manifest cannot be written. The manifest is only
	/// written after every table succeeded.
	pub fn Commit(
		mut self,

		Scanned:usize,

		Skipped:usize,
	) -> Result<(), String> {
		let Land_Root = super::Manifest::Land_Root();

		let Snapshot = super::Manifest::Commit_From(
			&self.Staging,
			&Land_Root,
			Scanned,
			Skipped,
		)?;

		let Entries = std::fs::read_dir(&self.Staging).map_err(|Why| {
			format!("fact staging {}: {Why}", self.Staging.display())
		})?;

		let mut Names:Vec<String> = Entries
			.filter_map(|Each| Each.ok())
			.map(|Each| Each.file_name().to_string_lossy().into_owned())
			.filter(|Name| {
				Name.ends_with(".json")
					&& Name != Hosted::FactSnapshot::File_Name
			})
			.collect();

		Names.sort();

		for Name in &Names {
			let Path = self.Staging.join(Name);

			let Bytes = std::fs::read(&Path).map_err(|Why| {
				format!("fact staging read {}: {Why}", Path.display())
			})?;

			let Text = String::from_utf8(Bytes).map_err(|Why| {
				format!("fact table {Name} is not UTF-8: {Why}")
			})?;

			Hosted::File::WriteChangedAtomic::Fn(
				&self.Final.join(Name),
				&Text,
			)?;
		}

		// The commit marker: written only after every table is in place.
		Snapshot.Write(&self.Final)?;

		self.Done = true;

		Ok(())
	}
}

impl Drop for Stage {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.Staging);

		let _ = std::fs::remove_file(&self.Lock);
	}
}
